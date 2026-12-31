//! Everything the web view can ask for.
//!
//! A device setting is written to the hardware first and saved only once the
//! device accepted it, so `config.toml` never holds a value it refused.

use std::collections::BTreeSet;
use std::time::Duration;

use molette_core::binding::{Action, Binding, ButtonId, GestureDirection, default_binding_for};
use molette_core::config::{
    Config, ConfigError, ConfigFile, PresenterButton, ScrollResolution, SmartShift,
    ThumbwheelSensitivity,
};
use molette_core::device_order::PhysicalDeviceKey;
use molette_core::hid::{
    DeviceRoute, Dpi, EasySwitchHosts, SmartShiftAutoDisengage, SmartShiftMode, SmartShiftStatus,
    TunableTorque,
};
use molette_ipc::AgentClient;
use serde::{Deserialize, Serialize};
use tarpc::context;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tokio::sync::Mutex;

use crate::agent::{self, AgentLink};
use crate::alerts::{self, Alert, Alerts};
use crate::assets::{self, Depot, RenderSide, model_candidates};
use crate::audio::{self, EndpointView, MicrophoneView};
use crate::camera::{self, CameraView, ControlView};
use crate::error::AppError;
use crate::headset::{self, HeadsetSettings, HeadsetView};
use crate::keyboard::{self, KeyboardChange, KeyboardSettings, KeyboardView};
use crate::mcp;
use crate::presenter::{self, PresenterView};
use crate::recorder;
use crate::update::{self, Updates};
use crate::view::{self, ActionView, AppView};

type Result<T> = std::result::Result<T, AppError>;

const SAVE_ATTEMPTS: u32 = 5;

/// Serializes this app's own read-modify-write cycles on `config.toml`.
#[derive(Default)]
pub struct ConfigEdits(Mutex<()>);

fn load_config() -> (Config, Option<String>) {
    match Config::load_or_default() {
        Ok(config) => (config, None),
        Err(error) => (Config::ephemeral(), Some(error.to_string())),
    }
}

/// Apply `change` to the file as it is now, save, and have the agent reload.
///
/// The agent writes the same file. The save fails rather than
/// overwrite another writer's edit, so a conflict re-reads and tries again.
async fn edit_config(app: &AppHandle, change: impl Fn(&mut Config)) -> Result<()> {
    let edits = app.state::<ConfigEdits>();
    let _guard = edits.0.lock().await;
    let mut attempt = 0;
    loop {
        attempt += 1;
        let (mut config, mut file) = ConfigFile::load_or_default()?;
        change(&mut config);
        match file.save(&config) {
            Ok(()) => break,
            Err(error) if attempt < SAVE_ATTEMPTS && is_transient(&error) => {
                tokio::time::sleep(Duration::from_millis(60)).await;
            }
            Err(error) => return Err(error.into()),
        }
    }
    // A stopped agent reads the file when it starts, so only a refusal matters.
    if let Ok(client) = app.state::<AgentLink>().client() {
        client
            .reload_config(context::current())
            .await?
            .map_err(|error| AppError::new("config_error", error.message))?;
    }
    agent::notify(app);
    Ok(())
}

fn is_transient(error: &ConfigError) -> bool {
    match error {
        ConfigError::Conflict { .. } => true,
        ConfigError::Write { source, .. } => source.kind() == std::io::ErrorKind::WouldBlock,
        _ => false,
    }
}

/// [`edit_config`] for one device. A live device also records its model and
/// route, which is what keeps it listed while it sleeps.
async fn edit_device(app: &AppHandle, key: &str, change: impl Fn(&mut Config)) -> Result<()> {
    let snapshot = app.state::<AgentLink>().snapshot();
    edit_config(app, |config| {
        if let Some(snapshot) = &snapshot {
            let live = view::live_devices(config, snapshot);
            if let Some(device) = live.iter().find(|device| device.key == key) {
                if config.device_identity(key).is_none() {
                    config.set_device_identity(key, device.identity());
                }
                if let Some(physical) = PhysicalDeviceKey::parse(key) {
                    config.adopt_route(&physical, &device.route_key, device.paired.capabilities);
                }
            }
        }
        change(config);
    })
    .await
}

/// A connected device: how to reach it, and which saved link it is on.
struct Target {
    client: AgentClient,
    route: DeviceRoute,
    route_key: String,
}

fn target(app: &AppHandle, key: &str) -> Result<Target> {
    let link = app.state::<AgentLink>();
    let client = link.client()?;
    let snapshot = link.snapshot().ok_or_else(AppError::agent_unavailable)?;
    let (config, _) = load_config();
    view::live_devices(&config, &snapshot)
        .into_iter()
        .find(|device| device.key == key && device.paired.online)
        .map(|device| Target {
            client,
            route: device.route,
            route_key: device.route_key,
        })
        .ok_or_else(AppError::device_not_found)
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| AppError::new("internal", error.to_string()))
}

// ── State ────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn get_state(link: State<'_, AgentLink>, updates: State<'_, Updates>) -> Result<AppView> {
    let (config, error) = load_config();
    let snapshot = link.snapshot();
    Ok(view::app_view(
        link.status(),
        snapshot.as_ref(),
        &config,
        error,
        updates.ready_version(),
    ))
}

#[derive(Debug, Serialize)]
pub struct CatalogEntry {
    category: &'static str,
    #[serde(flatten)]
    action: ActionView,
}

#[tauri::command]
pub fn action_catalog() -> Vec<CatalogEntry> {
    Action::catalog()
        .into_iter()
        .map(|action| CatalogEntry {
            category: action.category().label(),
            action: action.into(),
        })
        .collect()
}

#[tauri::command]
pub async fn device_render(
    app: AppHandle,
    key: String,
    side: RenderSide,
) -> Result<Option<String>> {
    let (config, _) = load_config();
    let live = app.state::<AgentLink>().snapshot().and_then(|snapshot| {
        view::live_devices(&config, &snapshot)
            .into_iter()
            .find(|device| device.key == key)
            .and_then(|device| device.paired.model_info.clone())
    });
    let saved = || config.device_identity(&key)?.model_info.clone();
    let Some(model) = live.or_else(saved) else {
        return Ok(None);
    };
    render(model_candidates(&model), model.extended_model_id, side).await
}

/// For devices the agent does not know, by catalogue model id.
#[tauri::command]
pub async fn model_render(model: String) -> Result<Option<String>> {
    render(vec![model], 0, RenderSide::Front).await
}

async fn render(candidates: Vec<String>, variant: u8, side: RenderSide) -> Result<Option<String>> {
    blocking(move || Depot::cached(&candidates, variant)?.render(side)).await
}

// ── Pointer ──────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct DpiView {
    current: u16,
    pub min: u16,
    pub max: u16,
    step: u16,
}

#[tauri::command]
pub async fn read_dpi(app: AppHandle, key: String) -> Result<DpiView> {
    let target = target(&app, &key)?;
    let info = target
        .client
        .read_dpi(context::current(), target.route)
        .await??;
    Ok(DpiView {
        current: info.current.into_inner(),
        min: info.capabilities.min().into_inner(),
        max: info.capabilities.max().into_inner(),
        step: info.capabilities.step_hint().into_inner().max(1),
    })
}

#[tauri::command]
pub async fn set_dpi(app: AppHandle, key: String, dpi: u16) -> Result<()> {
    let target = target(&app, &key)?;
    let dpi = Dpi::new(dpi);
    target
        .client
        .set_dpi(context::current(), target.route, dpi)
        .await??;
    edit_device(&app, &key, |config| {
        // A value saved for this link would win over the device's own.
        match link_overrides(config, &key, &target.route_key) {
            Some(overrides) if overrides.dpi.is_some() => overrides.dpi = Some(dpi),
            _ => config.set_dpi(&key, dpi),
        }
    })
    .await
}

fn link_overrides<'a>(
    config: &'a mut Config,
    key: &str,
    route_key: &str,
) -> Option<&'a mut molette_core::config::LinkOverrides> {
    Some(
        &mut config
            .devices
            .get_mut(key)?
            .links
            .get_mut(route_key)?
            .overrides,
    )
}

#[tauri::command]
pub async fn set_dpi_presets(app: AppHandle, key: String, presets: Vec<u16>) -> Result<()> {
    let presets: Vec<Dpi> = presets.into_iter().map(Dpi::new).collect();
    edit_device(&app, &key, |config| {
        config.set_dpi_presets(&key, presets.clone());
    })
    .await
}

// ── Wheel ────────────────────────────────────────────────────────────────

/// SmartShift in the UI's terms: `threshold` is `None` when the wheel never
/// releases by itself.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelSettings {
    pub ratchet: bool,
    threshold: Option<u8>,
    torque: Option<u8>,
}

impl From<SmartShiftStatus> for WheelSettings {
    fn from(status: SmartShiftStatus) -> Self {
        Self {
            ratchet: status.mode == SmartShiftMode::Ratchet,
            threshold: status
                .auto_disengage
                .threshold()
                .map(molette_core::hid::SmartShiftThreshold::into_inner),
            torque: status.tunable_torque.map(TunableTorque::into_inner),
        }
    }
}

impl TryFrom<WheelSettings> for SmartShiftStatus {
    type Error = AppError;

    fn try_from(settings: WheelSettings) -> Result<Self> {
        let invalid = |what: &str| AppError::new("invalid_value", format!("invalid {what}"));
        let auto_disengage = match settings.threshold {
            None => SmartShiftAutoDisengage::Permanent,
            Some(value) => SmartShiftAutoDisengage::try_from(value)
                .ok()
                .filter(|value| SmartShift::accepts_auto_disengage(*value))
                .ok_or_else(|| invalid("SmartShift threshold"))?,
        };
        Ok(Self {
            mode: if settings.ratchet {
                SmartShiftMode::Ratchet
            } else {
                SmartShiftMode::Free
            },
            auto_disengage,
            tunable_torque: settings
                .torque
                .map(TunableTorque::try_from)
                .transpose()
                .map_err(|_| invalid("wheel force"))?,
        })
    }
}

#[tauri::command]
pub async fn read_wheel(app: AppHandle, key: String) -> Result<WheelSettings> {
    let target = target(&app, &key)?;
    let status = target
        .client
        .read_smartshift(context::current(), target.route)
        .await??;
    Ok(status.into())
}

#[tauri::command]
pub async fn set_wheel(app: AppHandle, key: String, wheel: WheelSettings) -> Result<()> {
    let status = SmartShiftStatus::try_from(wheel)?;
    let target = target(&app, &key)?;
    target
        .client
        .set_smartshift(context::current(), target.route, status)
        .await??;
    edit_device(&app, &key, |config| {
        match link_overrides(config, &key, &target.route_key) {
            Some(overrides) if overrides.smartshift.is_some() => {
                overrides.smartshift = Some(status.into());
            }
            _ => config.set_smartshift(&key, status.into()),
        }
    })
    .await
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScrollPatch {
    pub invert: Option<bool>,
    pub high_resolution: Option<bool>,
    pub smooth_wheel: Option<bool>,
    pub thumbwheel_sensitivity: Option<u8>,
}

#[tauri::command]
pub async fn set_scroll(app: AppHandle, key: String, patch: ScrollPatch) -> Result<()> {
    let sensitivity = patch
        .thumbwheel_sensitivity
        .map(ThumbwheelSensitivity::try_from)
        .transpose()
        .map_err(|error| AppError::new("invalid_value", error.to_string()))?;
    let route_key = target(&app, &key).ok().map(|target| target.route_key);
    edit_device(&app, &key, |config| {
        let resolution = patch.high_resolution.map(|high| {
            if high {
                ScrollResolution::High
            } else {
                ScrollResolution::Low
            }
        });
        if let Some(invert) = patch.invert {
            config.set_invert_scroll(&key, invert);
        }
        if let Some(resolution) = resolution {
            config.set_scroll_resolution(&key, Some(resolution));
        }
        if let Some(overrides) = route_key
            .as_deref()
            .and_then(|route| link_overrides(config, &key, route))
        {
            if patch.invert.is_some() && overrides.invert_scroll.is_some() {
                overrides.invert_scroll = patch.invert;
            }
            if resolution.is_some() && overrides.scroll_resolution.is_some() {
                overrides.scroll_resolution = resolution;
            }
        }
        if let Some(smooth) = patch.smooth_wheel {
            config.set_smooth_wheel(&key, smooth);
        }
        if let Some(sensitivity) = sensitivity {
            config.set_device_thumbwheel_sensitivity(&key, Some(sensitivity));
        }
    })
    .await
}

// ── Buttons ──────────────────────────────────────────────────────────────

/// Bind `button`, everywhere or in one application. In an application, no
/// action means "same as everywhere".
#[tauri::command]
pub async fn set_binding(
    app: AppHandle,
    key: String,
    button: ButtonId,
    action: Option<Action>,
    profile: Option<String>,
) -> Result<()> {
    edit_device(&app, &key, |config| match (&profile, &action) {
        (Some(profile), action) => {
            config.set_per_app_binding(&key, profile, button, action.clone());
        }
        (None, Some(action)) => {
            config.set_gesture_mode(&key, button, false);
            config.set_binding(&key, button, Binding::Single(action.clone()));
        }
        (None, None) => {
            config.set_binding(&key, button, default_binding_for(button));
        }
    })
    .await
}

#[tauri::command]
pub async fn set_gesture_mode(
    app: AppHandle,
    key: String,
    button: ButtonId,
    enabled: bool,
) -> Result<()> {
    if enabled && !button.supports_gesture_mode() {
        return Err(AppError::new(
            "unsupported",
            "this button cannot hold gestures",
        ));
    }
    edit_device(&app, &key, |config| {
        config.set_gesture_mode(&key, button, enabled);
    })
    .await
}

#[tauri::command]
pub async fn set_gesture(
    app: AppHandle,
    key: String,
    button: ButtonId,
    direction: GestureDirection,
    action: Action,
) -> Result<()> {
    edit_device(&app, &key, |config| {
        config.set_gesture_direction(&key, button, direction, action.clone());
    })
    .await
}

#[tauri::command]
pub async fn remove_profile(app: AppHandle, key: String, profile: String) -> Result<()> {
    edit_device(&app, &key, |config| {
        config.remove_app_profile(&key, &profile);
    })
    .await
}

// ── Device ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn set_device_name(app: AppHandle, key: String, name: String) -> Result<()> {
    let name = name.trim();
    let name = (!name.is_empty()).then(|| name.to_owned());
    edit_device(&app, &key, |config| {
        config.set_device_custom_name(&key, name.clone());
    })
    .await
}

#[tauri::command]
pub async fn set_device_enabled(app: AppHandle, key: String, enabled: bool) -> Result<()> {
    edit_device(&app, &key, |config| {
        config.set_device_enabled(&key, enabled);
    })
    .await
}

#[tauri::command]
pub async fn read_hosts(app: AppHandle, key: String) -> Result<EasySwitchHosts> {
    let target = target(&app, &key)?;
    Ok(target
        .client
        .read_easy_switch_hosts(context::current(), target.route)
        .await??)
}

#[tauri::command]
pub async fn switch_host(app: AppHandle, key: String, host: u8) -> Result<()> {
    let target = target(&app, &key)?;
    Ok(target
        .client
        .switch_host(context::current(), target.route, host)
        .await??)
}

// ── Settings ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    launch_at_login: Option<bool>,
    show_in_tray: Option<bool>,
    low_battery_notifications: Option<bool>,
    low_battery_threshold: Option<u8>,
    low_battery_reminder: Option<bool>,
    full_battery_notifications: Option<bool>,
    low_battery_muted: Option<BTreeSet<String>>,
    lock_key_notifications: Option<bool>,
    capture_mouse_events: Option<bool>,
    auto_install_updates: Option<bool>,
}

#[tauri::command]
pub async fn set_settings(app: AppHandle, patch: SettingsPatch) -> Result<()> {
    edit_config(&app, |config| {
        let settings = &mut config.app_settings;
        for (field, value) in [
            (&mut settings.launch_at_login, patch.launch_at_login),
            (&mut settings.show_in_menu_bar, patch.show_in_tray),
            (
                &mut settings.low_battery_notifications,
                patch.low_battery_notifications,
            ),
            (
                &mut settings.low_battery_reminder,
                patch.low_battery_reminder,
            ),
            (
                &mut settings.full_battery_notifications,
                patch.full_battery_notifications,
            ),
            (
                &mut settings.lock_key_notifications,
                patch.lock_key_notifications,
            ),
            (
                &mut settings.capture_mouse_events,
                patch.capture_mouse_events,
            ),
            (
                &mut settings.auto_install_updates,
                patch.auto_install_updates,
            ),
        ] {
            if let Some(value) = value {
                *field = value;
            }
        }
        if let Some(threshold) = patch.low_battery_threshold {
            settings.low_battery_threshold = threshold.min(100);
        }
        if let Some(muted) = &patch.low_battery_muted {
            settings.low_battery_muted.clone_from(muted);
        }
    })
    .await
}

/// Show what the battery alerts look like.
#[tauri::command]
pub async fn try_battery_alert(app: AppHandle) -> Result<()> {
    let (config, _) = load_config();
    alerts::try_out(&app, &config.app_settings)
        .map_err(|error| AppError::new("alert_error", error.to_string()))
}

#[tauri::command]
pub fn battery_alerts(alerts: State<'_, Alerts>) -> Vec<Alert> {
    alerts.shown()
}

#[tauri::command]
pub async fn dismiss_battery_alerts(app: AppHandle) -> Result<()> {
    alerts::dismiss(&app).map_err(|error| AppError::new("alert_error", error.to_string()))
}

/// What to paste in an assistant's configuration for it to reach Molette.
#[tauri::command]
pub fn mcp_config() -> Result<String> {
    mcp::client_config().map_err(|error| AppError::new("internal", error.to_string()))
}

/// Look for an update now. Returns the version ready to install, if any.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<String>> {
    update::check_now(&app).await
}

/// Install the downloaded update now and come back.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<()> {
    blocking(move || update::install_and_reopen(&app)).await
}

// ── Cameras ──────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_cameras() -> Result<Vec<CameraView>> {
    blocking(camera::list).await
}

#[tauri::command]
pub async fn read_camera(id: String) -> Result<Vec<ControlView>> {
    blocking(move || camera::controls(&id)).await?
}

/// Write one control. The UI writes without saving while a slider moves.
#[tauri::command]
pub async fn set_camera(
    app: AppHandle,
    id: String,
    key: String,
    name: String,
    value: i32,
    save: bool,
) -> Result<()> {
    let control = name.clone();
    blocking(move || camera::write(&id, &control, value)).await??;
    if save {
        save_camera(&app, &key, &[(name.as_str(), value)]).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn reset_camera(app: AppHandle, id: String, key: String) -> Result<()> {
    let written = blocking(move || camera::reset(&id)).await??;
    save_camera(&app, &key, &written).await
}

async fn save_camera(app: &AppHandle, key: &str, values: &[(&str, i32)]) -> Result<()> {
    edit_config(app, |config| {
        let mut controls = config.camera_controls(key).unwrap_or_default();
        for (name, value) in values {
            controls.0.insert((*name).to_owned(), *value);
        }
        config.set_camera_controls(key, controls);
    })
    .await
}

// ── Headsets ─────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_headsets() -> Result<Vec<HeadsetView>> {
    blocking(headset::list).await?
}

#[tauri::command]
pub async fn read_headset(id: String) -> Result<HeadsetSettings> {
    blocking(move || headset::settings(&id)).await?
}

#[tauri::command]
pub async fn set_headset_sidetone(id: String, level: u8) -> Result<()> {
    blocking(move || headset::set_sidetone(&id, level)).await?
}

#[tauri::command]
pub async fn set_headset_sleep(id: String, minutes: u8) -> Result<()> {
    blocking(move || headset::set_sleep(&id, minutes)).await?
}

/// Keep key presses from other programs while a shortcut is recorded. Not
/// async: Tauri then runs it on the main thread, as the hook requires.
#[tauri::command]
pub fn claim_keys(claim: bool) -> Result<()> {
    recorder::claim_keys(claim)
}

// ── Audio ────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_microphones() -> Result<Vec<MicrophoneView>> {
    blocking(audio::microphones).await?
}

#[tauri::command]
pub async fn named_render(name: String) -> Result<Option<String>> {
    blocking(move || assets::named(&name)).await
}

/// The output and the input of the device with this name.
#[tauri::command]
pub async fn read_audio(name: String) -> Result<Vec<EndpointView>> {
    blocking(move || audio::endpoints(&name)).await?
}

#[tauri::command]
pub async fn set_audio_volume(id: String, percent: u8) -> Result<()> {
    blocking(move || audio::set_volume(&id, percent)).await?
}

#[tauri::command]
pub async fn set_audio_muted(id: String, muted: bool) -> Result<()> {
    blocking(move || audio::set_muted(&id, muted)).await?
}

#[tauri::command]
pub async fn set_audio_default(id: String) -> Result<()> {
    blocking(move || audio::set_default(&id)).await?
}

/// Send the microphone's level until it is unwatched or the window closes.
#[tauri::command]
pub async fn watch_microphone(
    window: WebviewWindow,
    id: String,
    on_level: Channel<f32>,
) -> Result<()> {
    blocking(move || {
        audio::watch_level(&id, |level| {
            window.is_visible().is_ok() && on_level.send(level).is_ok()
        })
    })
    .await?
}

#[tauri::command]
pub async fn unwatch_microphone() {
    audio::stop_watching();
}

// ── Presentation remotes ─────────────────────────────────────────────────

#[tauri::command]
pub async fn list_presenters() -> Result<Vec<PresenterView>> {
    let (config, _) = load_config();
    blocking(move || presenter::list(&config)).await?
}

/// Without an action, the button types its own key again.
#[tauri::command]
pub async fn set_presenter_button(
    app: AppHandle,
    button: PresenterButton,
    action: Option<Action>,
) -> Result<()> {
    edit_config(&app, |config| {
        let bindings = &mut config.presenter.bindings;
        match &action {
            Some(action) => bindings.insert(button, action.clone()),
            None => bindings.remove(&button),
        };
    })
    .await
}

/// Rebind the buttons in this program, or stop.
#[tauri::command]
pub async fn set_presenter_app(app: AppHandle, program: String, active: bool) -> Result<()> {
    edit_config(&app, |config| {
        let apps = &mut config.presenter.apps;
        if active {
            apps.insert(program.clone());
        } else {
            apps.remove(&program);
        }
    })
    .await
}

// ── Keyboards ────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_keyboards() -> Result<Vec<KeyboardView>> {
    blocking(keyboard::list).await?
}

#[tauri::command]
pub async fn read_keyboard(id: String) -> Result<KeyboardSettings> {
    blocking(move || keyboard::settings(&id)).await?
}

#[tauri::command]
pub async fn update_keyboard(id: String, change: KeyboardChange) -> Result<()> {
    blocking(move || keyboard::update(&id, change)).await?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wheel(threshold: Option<u8>, torque: Option<u8>) -> WheelSettings {
        WheelSettings {
            ratchet: true,
            threshold,
            torque,
        }
    }

    #[test]
    fn wheel_settings_survive_the_trip_to_the_device() {
        for settings in [wheel(Some(16), Some(50)), wheel(None, None)] {
            let status = SmartShiftStatus::try_from(settings).expect("valid settings");
            let back = WheelSettings::from(status);
            assert_eq!(back.ratchet, settings.ratchet);
            assert_eq!(back.threshold, settings.threshold);
            assert_eq!(back.torque, settings.torque);
        }
    }

    #[test]
    fn values_the_config_would_refuse_never_reach_the_device() {
        for settings in [wheel(Some(0), None), wheel(Some(16), Some(0))] {
            let error = SmartShiftStatus::try_from(settings).expect_err("invalid settings");
            assert_eq!(error.code, "invalid_value");
        }
    }
}
