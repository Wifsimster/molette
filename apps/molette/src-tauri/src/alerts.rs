//! On-screen alerts for batteries that need charging.
//!
//! Molette draws them in a small window of its own, above the others. Windows
//! would hide its notifications while "Do not disturb" is on.
//!
//! Each background run reads every battery once: the agent's devices, the
//! headsets and the keyboard. What was already announced is kept in a file,
//! because no process lives from one run to the next.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex as StdMutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use molette_core::config::{AppSettings, Config};
use molette_core::device::{BatteryLevel, BatteryStatus};
use molette_core::paths;
use molette_ipc::client::{Observer, connect_as};
use molette_ipc::{AgentSnapshot, ClientKind};
use serde::Serialize;
use tauri::utils::config::Color;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::Mutex;
use tracing::{info, warn};

use crate::agent::AgentLink;
use crate::view::live_devices;
use crate::{headset, keyboard, view};

/// How far above the threshold a battery must climb to count as charged, so
/// that a reading wobbling around it is not announced twice.
const RECHARGED: u8 = 10;
const REMINDER: u64 = 24 * 60 * 60;
const AGENT_ANSWER: Duration = Duration::from_secs(5);

/// When each low battery was last announced, in seconds since 1970.
type Announced = BTreeMap<String, u64>;

/// The window that shows the alerts.
pub const WINDOW: &str = "alert";
/// Tells that window to ask for its alerts again.
const CHANGED: &str = "alerts-changed";
/// In logical pixels. The interface lays out rows of the same height.
const WIDTH: f64 = 380.0;
const ROW: f64 = 72.0;
const MARGIN: f64 = 16.0;

/// A low battery on screen until the user closes the window.
#[derive(Debug, Clone, Serialize)]
pub struct Alert {
    #[serde(skip)]
    id: String,
    name: String,
    percentage: Option<u8>,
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
    charging: bool,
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
    if !settings.low_battery_notifications {
        // Turning the alerts back on starts afresh.
        save(&Announced::new());
        return;
    }
    let mut announced = load();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let mut due = readings(app, &config).await;
    due.retain(|reading| is_due(&mut announced, reading, settings, now));
    let alerts: Vec<Alert> = due.into_iter().map(Alert::from).collect();
    if !alerts.is_empty() {
        let ids: Vec<String> = alerts.iter().map(|alert| alert.id.clone()).collect();
        match show(app, alerts) {
            Ok(()) => {
                info!(devices = ?ids, "announced low batteries");
                announced.extend(ids.into_iter().map(|id| (id, now)));
            }
            Err(error) => warn!(%error, "could not show a battery alert"),
        }
    }
    save(&announced);
}

/// Whether to announce this battery now. Forgets it once it is charged.
fn is_due(announced: &mut Announced, reading: &Reading, settings: &AppSettings, now: u64) -> bool {
    let threshold = settings.low_battery_threshold;
    let (low, recharged) = match reading.charge {
        Charge::Percent(percent) => (
            percent <= threshold,
            percent >= threshold.saturating_add(RECHARGED).min(100),
        ),
        Charge::Level { low } => (low, !low),
    };
    if reading.charging || recharged {
        announced.remove(&reading.id);
        return false;
    }
    if !low || settings.low_battery_muted.contains(&reading.id) {
        return false;
    }
    announced
        .get(&reading.id)
        .is_none_or(|last| settings.low_battery_reminder && now.saturating_sub(*last) >= REMINDER)
}

impl From<Reading> for Alert {
    fn from(reading: Reading) -> Self {
        Self {
            id: reading.id,
            name: reading.name,
            percentage: match reading.charge {
                Charge::Percent(percent) => Some(percent),
                Charge::Level { .. } => None,
            },
        }
    }
}

/// Show a sample, so the user knows what to expect.
pub fn try_out(app: &AppHandle) -> tauri::Result<()> {
    let sample = Alert {
        id: "sample".into(),
        name: "Exemple".into(),
        percentage: Some(15),
    };
    show(app, vec![sample])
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
            .title("Batterie faible")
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
                name: view::device_name(config, &device),
                id: device.key,
            })
        })
        .collect()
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
                name: headset.name.into(),
                charge: Charge::Percent(battery.percentage),
                charging: battery.charging,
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
        }
    }

    /// Feed readings in order and tell which ones are announced.
    fn run(settings: &AppSettings, readings: &[(u8, bool, u64)]) -> Vec<bool> {
        let mut announced = Announced::new();
        readings
            .iter()
            .map(|&(percent, charging, now)| {
                let due = is_due(&mut announced, &reading(percent, charging), settings, now);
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
        let mut announced = Announced::new();
        let mut at = |low| {
            let reading = Reading {
                charge: Charge::Level { low },
                ..reading(0, false)
            };
            is_due(&mut announced, &reading, &settings, 0)
        };
        assert!(!at(false));
        assert!(at(true));
    }
}
