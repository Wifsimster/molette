//! On-screen alerts for batteries that need charging, or that are done.
//!
//! Molette draws them in a small window of its own, above the others. Windows
//! would hide its notifications while "Do not disturb" is on.
//!
//! Each background run reads every battery once: the agent's devices, the
//! headsets, the microphones and the keyboard. What was already announced is kept in a file,
//! because no process lives from one run to the next.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex as StdMutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use molette_core::config::{AppSettings, Config};
use molette_core::device::{BatteryInfo, BatteryLevel, BatteryStatus};
use molette_core::paths;
use molette_ipc::client::{Observer, connect_as};
use molette_ipc::{AgentSnapshot, ClientKind};
use serde::{Deserialize, Serialize};
use tauri::utils::config::Color;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::Mutex;
use tracing::{info, warn};

use crate::agent::AgentLink;
use crate::view::live_devices;
use crate::{audio, headset, keyboard, view};

/// How far a battery must move away from what was announced, so that a reading
/// wobbling around it is not announced twice.
const MARGIN_PERCENT: u8 = 10;
const REMINDER: u64 = 24 * 60 * 60;
const AGENT_ANSWER: Duration = Duration::from_secs(5);

/// What the user was already told.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Announced {
    /// When each low battery was last announced, in seconds since 1970.
    low: BTreeMap<String, u64>,
    /// The batteries announced as full since they were last used.
    full: BTreeSet<String>,
}

/// The window that shows the alerts.
pub const WINDOW: &str = "alert";
/// Tells that window to ask for its alerts again.
const CHANGED: &str = "alerts-changed";
/// In logical pixels. The interface lays out rows of the same height.
const WIDTH: f64 = 380.0;
const ROW: f64 = 72.0;
const MARGIN: f64 = 16.0;

/// A low or full battery, on screen until the user closes the window.
#[derive(Debug, Clone, Serialize)]
pub struct Alert {
    #[serde(skip)]
    id: String,
    name: String,
    percentage: Option<u8>,
    /// To unplug rather than to charge.
    full: bool,
}

#[derive(Default)]
pub struct Alerts(StdMutex<Vec<Alert>>);

impl Alerts {
    fn with<T>(&self, f: impl FnOnce(&mut Vec<Alert>) -> T) -> T {
        f(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn shown(&self) -> Vec<Alert> {
        self.with(|alerts| alerts.clone())
    }
}

struct Reading {
    id: String,
    name: String,
    charge: Charge,
    /// On the cable, even once full.
    charging: bool,
    /// Full and still on the cable.
    full: bool,
}

#[derive(Clone, Copy)]
enum Charge {
    Percent(u8),
    /// Some mice only tell whether they are low.
    Level {
        low: bool,
    },
}

/// Announce the batteries that need it, one check at a time.
pub async fn check(app: &AppHandle) {
    static CHECKING: Mutex<()> = Mutex::const_new(());
    let _guard = CHECKING.lock().await;
    let Ok(config) = Config::load_or_default() else {
        return;
    };
    let settings = &config.app_settings;
    let mut announced = load();
    // Turning alerts back on starts afresh.
    if !settings.low_battery_notifications {
        announced.low.clear();
    }
    if !settings.full_battery_notifications {
        announced.full.clear();
    }
    if !settings.low_battery_notifications && !settings.full_battery_notifications {
        save(&announced);
        return;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let mut due = readings(app, &config).await;
    due.retain(|reading| {
        // Both look at every reading: each forgets what is over.
        let low = is_low_due(&mut announced.low, reading, settings, now);
        let full = is_full_due(&mut announced.full, reading, settings);
        low || full
    });
    let alerts: Vec<Alert> = due.into_iter().map(Alert::from).collect();
    if !alerts.is_empty() {
        match show(app, alerts.clone()) {
            Ok(()) => {
                info!(?alerts, "announced batteries");
                for Alert { id, full, .. } in alerts {
                    if full {
                        announced.full.insert(id);
                    } else {
                        announced.low.insert(id, now);
                    }
                }
            }
            Err(error) => warn!(%error, "could not show a battery alert"),
        }
    }
    save(&announced);
}

/// Whether to announce this battery as low now. Forgets it once it is charged.
fn is_low_due(
    announced: &mut BTreeMap<String, u64>,
    reading: &Reading,
    settings: &AppSettings,
    now: u64,
) -> bool {
    let threshold = settings.low_battery_threshold;
    let (low, recharged) = match reading.charge {
        Charge::Percent(percent) => (
            percent <= threshold,
            percent >= threshold.saturating_add(MARGIN_PERCENT).min(100),
        ),
        Charge::Level { low } => (low, !low),
    };
    if reading.charging || recharged {
        announced.remove(&reading.id);
        return false;
    }
    if !low
        || !settings.low_battery_notifications
        || settings.low_battery_muted.contains(&reading.id)
    {
        return false;
    }
    announced
        .get(&reading.id)
        .is_none_or(|last| settings.low_battery_reminder && now.saturating_sub(*last) >= REMINDER)
}

/// Whether to announce this battery as full now. Forgets it once it was used
/// off its cable: on it, a full battery goes down a little, then up again.
fn is_full_due(
    announced: &mut BTreeSet<String>,
    reading: &Reading,
    settings: &AppSettings,
) -> bool {
    let used = match reading.charge {
        Charge::Percent(percent) if reading.charging => percent <= 100 - MARGIN_PERCENT,
        Charge::Percent(percent) => percent < 100,
        Charge::Level { .. } => !reading.charging,
    };
    if !reading.full {
        if used {
            announced.remove(&reading.id);
        }
        return false;
    }
    settings.full_battery_notifications
        && !settings.low_battery_muted.contains(&reading.id)
        && !announced.contains(&reading.id)
}

impl From<Reading> for Alert {
    fn from(reading: Reading) -> Self {
        Self {
            full: reading.full,
            id: reading.id,
            name: reading.name,
            percentage: match reading.charge {
                Charge::Percent(percent) => Some(percent),
                Charge::Level { .. } => None,
            },
        }
    }
}

/// Show a sample of each alert that is on, so the user knows what to expect.
pub fn try_out(app: &AppHandle, settings: &AppSettings) -> tauri::Result<()> {
    let sample = |id: &str, name: &str, percentage, full| Alert {
        id: id.into(),
        name: name.into(),
        percentage: Some(percentage),
        full,
    };
    let mut samples = Vec::new();
    if settings.low_battery_notifications {
        samples.push(sample("sample-low", "Exemple à recharger", 15, false));
    }
    if settings.full_battery_notifications {
        samples.push(sample("sample-full", "Exemple chargé", 100, true));
    }
    show(app, samples)
}

/// Add alerts to the window, opening it in the corner of the main screen. It
/// never takes the focus: the user may be typing or playing.
fn show(app: &AppHandle, alerts: Vec<Alert>) -> tauri::Result<()> {
    let rows = app.state::<Alerts>().with(|shown| {
        shown.retain(|old| alerts.iter().all(|new| new.id != old.id));
        shown.extend(alerts);
        shown.len()
    });
    let window = if let Some(window) = app.get_webview_window(WINDOW) {
        app.emit_to(WINDOW, CHANGED, ())?;
        window
    } else {
        WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::default())
            .title("Batterie")
            .background_color(Color(10, 10, 10, 255))
            .decorations(false)
            .resizable(false)
            .skip_taskbar(true)
            .always_on_top(true)
            .focused(false)
            .focusable(false)
            .visible(false)
            .build()?
    };
    let height = f64::from(u32::try_from(rows).unwrap_or(1)) * ROW;
    window.set_size(tauri::LogicalSize::new(WIDTH, height))?;
    if let Some(screen) = window.primary_monitor()? {
        let area = screen.work_area();
        let scale = screen.scale_factor();
        let corner = tauri::PhysicalPosition::new(
            f64::from(area.position.x) + f64::from(area.size.width) - (WIDTH + MARGIN) * scale,
            f64::from(area.position.y) + f64::from(area.size.height) - (height + MARGIN) * scale,
        );
        window.set_position(corner)?;
    }
    window.show()
}

pub fn dismiss(app: &AppHandle) -> tauri::Result<()> {
    app.state::<Alerts>().with(Vec::clear);
    app.get_webview_window(WINDOW)
        .map_or(Ok(()), |window| window.close())
}

// ── Readings ─────────────────────────────────────────────────────────────

/// The batteries of the devices that answer right now.
async fn readings(app: &AppHandle, config: &Config) -> Vec<Reading> {
    let mut readings = snapshot(app)
        .await
        .map(|snapshot| of_agent(config, &snapshot))
        .unwrap_or_default();
    let others = tauri::async_runtime::spawn_blocking(|| {
        let mut others = of_headsets();
        others.extend(of_microphones());
        others.extend(of_keyboards());
        others
    });
    readings.extend(others.await.unwrap_or_default());
    readings
}

/// What the agent sees, from the window's link or from one of our own.
async fn snapshot(app: &AppHandle) -> Option<AgentSnapshot> {
    if let Some(snapshot) = app.state::<AgentLink>().snapshot() {
        return Some(snapshot);
    }
    let client = connect_as(ClientKind::Gui).await.ok()?;
    let mut observer = Observer::state(client);
    let answer = tokio::time::timeout(AGENT_ANSWER, observer.next()).await;
    Some(answer.ok()?.ok()??.snapshot)
}

fn of_agent(config: &Config, snapshot: &AgentSnapshot) -> Vec<Reading> {
    live_devices(config, snapshot)
        .into_iter()
        .filter(|device| device.paired.online)
        .filter_map(|device| {
            let battery = device.paired.battery.as_ref()?;
            Some(Reading {
                charge: match battery.percentage {
                    Some(percent) => Charge::Percent(percent),
                    None => Charge::Level {
                        low: matches!(battery.level, BatteryLevel::Low | BatteryLevel::Critical),
                    },
                },
                charging: matches!(
                    battery.status,
                    BatteryStatus::Charging | BatteryStatus::ChargingSlow | BatteryStatus::Full
                ),
                full: is_full(battery),
                name: view::device_name(config, &device),
                id: device.key,
            })
        })
        .collect()
}

/// Some mice say when they are done, others keep charging at 100 %.
fn is_full(battery: &BatteryInfo) -> bool {
    match battery.status {
        BatteryStatus::Full => true,
        BatteryStatus::Charging | BatteryStatus::ChargingSlow => battery.percentage == Some(100),
        _ => false,
    }
}

fn of_headsets() -> Vec<Reading> {
    headset::list()
        .inspect_err(|error| warn!(?error, "could not list the headsets"))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|headset| {
            let battery = headset.battery?;
            Some(Reading {
                id: headset.model,
                name: headset.name,
                charge: Charge::Percent(battery.percentage),
                charging: battery.charging || battery.full,
                full: battery.full || (battery.charging && battery.percentage == 100),
            })
        })
        .collect()
}

fn of_microphones() -> Vec<Reading> {
    audio::microphones()
        .inspect_err(|error| warn!(?error, "could not list the microphones"))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|microphone| {
            let battery = microphone.battery?;
            Some(Reading {
                id: microphone.id,
                name: microphone.name,
                charge: Charge::Percent(battery.percentage),
                charging: battery.charging || battery.full,
                full: battery.full || (battery.charging && battery.percentage == 100),
            })
        })
        .collect()
}

fn of_keyboards() -> Vec<Reading> {
    keyboard::list()
        .inspect_err(|error| warn!(?error, "could not list the keyboards"))
        .unwrap_or_default()
        .into_iter()
        // A sleeping keyboard only has an old reading to offer.
        .filter(|keyboard| keyboard.online)
        .map(|keyboard| Reading {
            id: keyboard.name.into(),
            name: keyboard.name.into(),
            // Without a percentage, the cable is in.
            charge: Charge::Percent(keyboard.battery.percentage.unwrap_or(100)),
            charging: keyboard.battery.charging,
            // It answers 100 as soon as the cable is in.
            full: false,
        })
        .collect()
}

// ── What was announced ───────────────────────────────────────────────────

fn file() -> Option<PathBuf> {
    Some(paths::data_dir().ok()?.join("battery-alerts.json"))
}

fn load() -> Announced {
    file()
        .and_then(|path| fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save(announced: &Announced) {
    let Some(path) = file() else { return };
    let saved = serde_json::to_vec(announced)
        .map_err(io::Error::from)
        .and_then(|bytes| fs::write(path, bytes));
    if let Err(error) = saved {
        warn!(%error, "could not remember which batteries were announced");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = REMINDER;

    fn reading(percent: u8, charging: bool) -> Reading {
        Reading {
            id: "mouse".into(),
            name: "Mouse".into(),
            charge: Charge::Percent(percent),
            charging,
            full: charging && percent == 100,
        }
    }

    /// Feed readings in order and tell which ones are announced.
    fn run(settings: &AppSettings, readings: &[(u8, bool, u64)]) -> Vec<bool> {
        let mut announced = BTreeMap::new();
        readings
            .iter()
            .map(|&(percent, charging, now)| {
                let due = is_low_due(&mut announced, &reading(percent, charging), settings, now);
                if due {
                    announced.insert("mouse".into(), now);
                }
                due
            })
            .collect()
    }

    #[test]
    fn a_low_battery_is_announced_once_until_charged() {
        let settings = AppSettings::default();
        assert_eq!(
            run(
                &settings,
                &[
                    (21, false, 0),
                    (20, false, 1),
                    (22, false, 2),
                    (19, false, 3),
                    (19, true, 4),
                    (18, false, 5),
                    (30, false, 6),
                    (20, false, 7),
                ]
            ),
            [false, true, false, false, false, true, false, true]
        );
    }

    #[test]
    fn the_reminder_comes_back_after_a_day() {
        let mut settings = AppSettings::default();
        let low = [(10, false, 0), (9, false, DAY - 1), (8, false, DAY)];
        assert_eq!(run(&settings, &low), [true, false, true]);
        settings.low_battery_reminder = false;
        assert_eq!(run(&settings, &low), [true, false, false]);
    }

    #[test]
    fn the_threshold_and_the_muted_devices_are_the_users() {
        let mut settings = AppSettings {
            low_battery_threshold: 50,
            ..AppSettings::default()
        };
        assert_eq!(run(&settings, &[(50, false, 0)]), [true]);
        settings.low_battery_muted.insert("mouse".into());
        assert_eq!(run(&settings, &[(5, false, 0)]), [false]);
    }

    #[test]
    fn a_device_without_a_percentage_is_announced_by_its_level() {
        let settings = AppSettings::default();
        let mut announced = BTreeMap::new();
        let mut at = |low| {
            let reading = Reading {
                charge: Charge::Level { low },
                ..reading(0, false)
            };
            is_low_due(&mut announced, &reading, &settings, 0)
        };
        assert!(!at(false));
        assert!(at(true));
    }

    /// Feed readings in order and tell which ones are announced as full.
    fn run_full(settings: &AppSettings, readings: &[(u8, bool)]) -> Vec<bool> {
        let mut announced = BTreeSet::new();
        readings
            .iter()
            .map(|&(percent, charging)| {
                let due = is_full_due(&mut announced, &reading(percent, charging), settings);
                if due {
                    announced.insert("mouse".into());
                }
                due
            })
            .collect()
    }

    #[test]
    fn a_full_battery_is_announced_once_until_used() {
        assert_eq!(
            run_full(
                &AppSettings::default(),
                &[
                    (99, true),
                    (100, true),
                    (100, true),
                    // Topped up on the cable, then unplugged for a moment.
                    (98, true),
                    (100, true),
                    (100, false),
                    (100, true),
                    // Used, then charged again.
                    (97, false),
                    (100, true),
                ]
            ),
            [false, true, false, false, false, false, false, false, true]
        );
    }

    #[test]
    fn a_charge_that_ends_below_100_is_announced_once() {
        let settings = AppSettings::default();
        let mut announced = BTreeSet::new();
        let done = Reading {
            full: true,
            ..reading(97, true)
        };
        assert!(is_full_due(&mut announced, &done, &settings));
        announced.insert(done.id.clone());
        assert!(!is_full_due(&mut announced, &done, &settings));
    }

    #[test]
    fn a_full_battery_off_its_cable_is_not_announced() {
        assert_eq!(run_full(&AppSettings::default(), &[(100, false)]), [false]);
    }

    #[test]
    fn each_kind_of_alert_has_its_switch_and_shares_the_muted_devices() {
        let mut settings = AppSettings {
            low_battery_notifications: false,
            ..AppSettings::default()
        };
        assert_eq!(run(&settings, &[(5, false, 0)]), [false]);
        assert_eq!(run_full(&settings, &[(100, true)]), [true]);
        settings.low_battery_muted.insert("mouse".into());
        assert_eq!(run_full(&settings, &[(100, true)]), [false]);
        settings = AppSettings {
            full_battery_notifications: false,
            ..AppSettings::default()
        };
        assert_eq!(run(&settings, &[(5, false, 0)]), [true]);
        assert_eq!(run_full(&settings, &[(100, true)]), [false]);
    }

    #[test]
    fn a_mouse_is_full_when_it_says_so_or_charges_at_100() {
        let full = |percentage, status| {
            is_full(&BatteryInfo {
                percentage,
                level: BatteryLevel::Full,
                status,
            })
        };
        assert!(full(None, BatteryStatus::Full));
        assert!(full(Some(100), BatteryStatus::Charging));
        assert!(!full(Some(99), BatteryStatus::Charging));
        assert!(!full(None, BatteryStatus::Charging));
        assert!(!full(Some(100), BatteryStatus::Discharging));
    }
}
