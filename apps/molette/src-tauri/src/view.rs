//! What the web view renders: the agent's live snapshot joined with the saved
//! configuration, in one serializable value.

use std::collections::{BTreeMap, BTreeSet};

use molette_core::binding::{Action, Binding, ButtonId, GestureDirection, default_binding_for};
use molette_core::bindings::button_bindings_for;
use molette_core::config::{
    AppSettings, Config, DeviceIdentity as SavedIdentity, ScrollResolution,
};
use molette_core::device::{
    BatteryInfo, Capabilities, DeviceInventory, DeviceKind, DeviceModelInfo, PairedDevice,
    prettify_codename,
};
use molette_core::device_order::{DeviceIdentity, DeviceStableId};
use molette_core::hid::DeviceRoute;
use molette_ipc::{AgentSnapshot, InventoryHealth};
use serde::Serialize;

use crate::agent::LinkStatus;
use crate::assets::{Depot, Hotspot, model_candidates};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppView {
    pub link: LinkStatus,
    pub version: &'static str,
    /// A downloaded update, waiting to be installed.
    pub update: Option<String>,
    pub hook_installed: bool,
    pub scanning: bool,
    pub config_error: Option<String>,
    pub devices: Vec<DeviceView>,
    pub recent_apps: Vec<AppRef>,
    pub settings: SettingsView,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppRef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceView {
    pub key: String,
    pub name: String,
    pub model_name: String,
    pub kind: DeviceKind,
    pub online: bool,
    pub enabled: bool,
    /// Moves when a setting changed on the device itself.
    pub settings_revision: u64,
    pub connection: Option<String>,
    pub battery: Option<BatteryInfo>,
    pub capabilities: Capabilities,
    pub hotspots: Vec<HotspotView>,
    pub buttons: Vec<ButtonView>,
    pub profiles: Vec<ProfileView>,
    pub dpi_presets: Vec<u16>,
    pub scroll: ScrollView,
}

/// Where a control sits on the buttons render, in percent of the image.
#[derive(Debug, Serialize)]
pub struct HotspotView {
    pub x: f32,
    pub y: f32,
    pub buttons: &'static [ButtonId],
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ButtonView {
    pub id: ButtonId,
    pub gesture_capable: bool,
    pub is_default: bool,
    pub binding: BindingView,
}

/// A binding with the English label of each action, the fallback for actions
/// the UI has no translation for.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum BindingView {
    Single {
        action: ActionView,
    },
    Gesture {
        directions: BTreeMap<GestureDirection, ActionView>,
    },
    /// A long press or a held wheel, which only `config.toml` edits.
    Advanced {
        action: ActionView,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct ActionView {
    pub value: Action,
    pub label: String,
}

impl From<Action> for ActionView {
    fn from(value: Action) -> Self {
        Self {
            label: value.label(),
            value,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ProfileView {
    pub app: String,
    pub overrides: BTreeMap<ButtonId, ActionView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScrollView {
    pub invert: bool,
    /// `None` leaves the device's own resolution alone.
    pub high_resolution: Option<bool>,
    pub smooth_wheel: bool,
    pub thumbwheel_sensitivity: u8,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one independent switch per setting"
)]
pub struct SettingsView {
    pub launch_at_login: bool,
    pub show_in_tray: bool,
    pub low_battery_notifications: bool,
    pub low_battery_threshold: u8,
    pub low_battery_reminder: bool,
    pub full_battery_notifications: bool,
    pub low_battery_muted: BTreeSet<String>,
    pub lock_key_notifications: bool,
    pub capture_mouse_events: bool,
    pub auto_install_updates: bool,
}

impl From<&AppSettings> for SettingsView {
    fn from(settings: &AppSettings) -> Self {
        Self {
            launch_at_login: settings.launch_at_login,
            show_in_tray: settings.show_in_menu_bar,
            low_battery_notifications: settings.low_battery_notifications,
            low_battery_threshold: settings.low_battery_threshold,
            low_battery_reminder: settings.low_battery_reminder,
            full_battery_notifications: settings.full_battery_notifications,
            low_battery_muted: settings.low_battery_muted.clone(),
            lock_key_notifications: settings.lock_key_notifications,
            capture_mouse_events: settings.capture_mouse_events,
            auto_install_updates: settings.auto_install_updates,
        }
    }
}

/// A device the agent sees right now, with the configuration key it owns.
pub struct LiveDevice<'a> {
    pub key: String,
    pub route: DeviceRoute,
    pub route_key: String,
    pub paired: &'a PairedDevice,
    inventory: &'a DeviceInventory,
}

/// Every live device that has a persistent identity to save settings under.
pub fn live_devices<'a>(config: &Config, snapshot: &'a AgentSnapshot) -> Vec<LiveDevice<'a>> {
    snapshot
        .inventory
        .iter()
        .flat_map(|inventory| {
            inventory
                .paired
                .iter()
                .map(move |paired| (inventory, paired))
        })
        .filter_map(|(inventory, paired)| {
            let route = DeviceRoute::for_slot(inventory, paired.slot)?;
            let model = paired.model_info.as_ref();
            let serial = model.and_then(|model| model.serial_number.as_deref());
            let unit_id = model.map_or([0; 4], |model| model.unit_id);
            let stable = DeviceStableId::from_parts(Some(&route), paired.slot, serial, unit_id);
            let identity = model.map(|_| DeviceIdentity::from_parts(serial, unit_id));
            let key = config.resolve_device_key(&stable, identity.as_ref())?;
            Some(LiveDevice {
                key: key.into_string(),
                route,
                route_key: stable.route_key(),
                paired,
                inventory,
            })
        })
        .collect()
}

impl LiveDevice<'_> {
    /// The model record Molette keeps so a sleeping device stays listed.
    pub fn identity(&self) -> SavedIdentity {
        SavedIdentity {
            display_name: model_name(
                self.paired.model_info.as_ref(),
                self.paired.codename.as_deref(),
            ),
            model_info: self.paired.model_info.clone(),
            codename: self.paired.codename.clone(),
            kind: self.paired.kind,
            capabilities: self.capabilities(),
            light_capabilities: None,
            driver_id: None,
            registry_model_id: None,
        }
        .without_unit_identifiers()
    }

    fn capabilities(&self) -> Capabilities {
        self.paired
            .capabilities
            .unwrap_or_else(|| Capabilities::presumed_from_kind(self.paired.kind))
    }
}

fn depot(model: Option<&DeviceModelInfo>) -> Option<Depot> {
    let model = model?;
    Depot::cached(&model_candidates(model), model.extended_model_id)
}

fn model_name(model: Option<&DeviceModelInfo>, codename: Option<&str>) -> String {
    codename
        .map(prettify_codename)
        .or_else(|| depot(model).map(|depot| depot.entry.display_name))
        .unwrap_or_else(|| "Logitech".into())
}

/// What the user calls a live device.
pub fn device_name(config: &Config, device: &LiveDevice<'_>) -> String {
    config
        .device_custom_name(&device.key)
        .map_or_else(|| device.identity().display_name, ToOwned::to_owned)
}

pub fn app_view(
    link: LinkStatus,
    snapshot: Option<&AgentSnapshot>,
    config: &Config,
    config_error: Option<String>,
    update: Option<String>,
) -> AppView {
    let live = snapshot
        .map(|snapshot| live_devices(config, snapshot))
        .unwrap_or_default();
    let mut devices: Vec<DeviceView> = live
        .iter()
        .map(|device| {
            device_view(
                config,
                &device.key,
                &Known {
                    name: model_name(
                        device.paired.model_info.as_ref(),
                        device.paired.codename.as_deref(),
                    ),
                    kind: device.paired.kind,
                    capabilities: device.capabilities(),
                    model: device.paired.model_info.as_ref(),
                },
                Some(device),
            )
        })
        .collect();
    // Devices that sleep or are switched off keep their bindings editable.
    for (key, identity) in config.known_identities() {
        let listed = devices.iter().any(|device| device.key == key);
        if listed || identity.kind == DeviceKind::Camera || identity.driver_id.is_some() {
            continue;
        }
        devices.push(device_view(
            config,
            key,
            &Known {
                name: identity.display_name.clone(),
                kind: identity.kind,
                capabilities: identity.capabilities,
                model: identity.model_info.as_ref(),
            },
            None,
        ));
    }
    AppView {
        link,
        version: env!("CARGO_PKG_VERSION"),
        update,
        hook_installed: snapshot.is_some_and(|snapshot| snapshot.status.hook_installed),
        scanning: snapshot
            .is_none_or(|snapshot| snapshot.status.inventory == InventoryHealth::Scanning),
        config_error,
        devices,
        recent_apps: snapshot
            .map(|snapshot| {
                snapshot
                    .foreground
                    .recent
                    .iter()
                    .filter(|app| !is_molette(&app.id))
                    .map(|app| AppRef {
                        id: app.id.clone(),
                        name: app.display_name.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        settings: SettingsView::from(&config.app_settings),
    }
}

fn is_molette(app_id: &str) -> bool {
    app_id.ends_with("\\molette.exe")
}

struct Known<'a> {
    name: String,
    kind: DeviceKind,
    capabilities: Capabilities,
    model: Option<&'a DeviceModelInfo>,
}

fn device_view(
    config: &Config,
    key: &str,
    known: &Known<'_>,
    live: Option<&LiveDevice<'_>>,
) -> DeviceView {
    let hotspots = depot(known.model)
        .map(|depot| depot.hotspots())
        .unwrap_or_default();
    let saved = config.devices.get(key);
    let route_key = live.map(|device| device.route_key.as_str());
    let resolution = saved.and_then(|device| match route_key {
        Some(route) => device.effective_scroll_resolution(route),
        None => device.scroll_resolution,
    });
    let invert = saved.is_some_and(|device| match route_key {
        Some(route) => device.effective_invert_scroll(route),
        None => device.invert_scroll,
    });
    DeviceView {
        key: key.to_owned(),
        name: config
            .device_custom_name(key)
            .map_or_else(|| known.name.clone(), ToOwned::to_owned),
        model_name: known.name.clone(),
        kind: known.kind,
        online: live.is_some_and(|device| device.paired.online),
        enabled: config.device_enabled(key),
        settings_revision: live.map_or(0, |device| device.paired.settings_revision),
        connection: live.map(|device| device.inventory.receiver.name.clone()),
        battery: live.and_then(|device| device.paired.battery.clone()),
        capabilities: known.capabilities,
        buttons: if known.capabilities.buttons && known.kind != DeviceKind::Keyboard {
            buttons(config, key, &hotspots, known.capabilities)
        } else {
            Vec::new()
        },
        hotspots: hotspots
            .iter()
            .map(|hotspot| HotspotView {
                x: hotspot.x,
                y: hotspot.y,
                buttons: slot_buttons(&hotspot.slot),
            })
            .filter(|hotspot| !hotspot.buttons.is_empty())
            .collect(),
        profiles: config
            .app_profiles(key)
            .map(|app| ProfileView {
                app: app.to_owned(),
                overrides: config
                    .per_app_overrides(key, app)
                    .into_iter()
                    .flatten()
                    .map(|(button, action)| (*button, action.clone().into()))
                    .collect(),
            })
            .collect(),
        dpi_presets: config
            .dpi_presets(key)
            .into_iter()
            .map(molette_core::hid::Dpi::into_inner)
            .collect(),
        scroll: ScrollView {
            invert,
            high_resolution: resolution.map(|resolution| resolution == ScrollResolution::High),
            smooth_wheel: config.smooth_wheel(key),
            thumbwheel_sensitivity: config.thumbwheel_sensitivity(key).into_inner(),
        },
    }
}

/// The rebindable controls of a model, from its render's hotspots; a model
/// without hotspots gets the controls every Logitech mouse has.
fn buttons(
    config: &Config,
    key: &str,
    hotspots: &[Hotspot],
    capabilities: Capabilities,
) -> Vec<ButtonView> {
    let mut ids: Vec<ButtonId> = hotspots
        .iter()
        .flat_map(|hotspot| slot_buttons(&hotspot.slot))
        .copied()
        .collect();
    if ids.is_empty() {
        ids = vec![ButtonId::MiddleClick, ButtonId::Back, ButtonId::Forward];
        if capabilities.thumbwheel {
            ids.extend([ButtonId::ThumbwheelScrollUp, ButtonId::ThumbwheelScrollDown]);
        }
    }
    let bindings = button_bindings_for(config, Some(key), None, None);
    ids.into_iter()
        .filter_map(|id| {
            // The dedicated gesture button defaults to a gesture map, which
            // the one-action projection above does not know about.
            let stored = config
                .devices
                .get(key)
                .and_then(|device| device.bindings.get(&id));
            let default = default_binding_for(id);
            let binding = if stored.is_none() && default.is_gesture() {
                default.clone()
            } else {
                bindings.get(&id)?.clone()
            };
            Some(ButtonView {
                id,
                gesture_capable: id.supports_gesture_mode()
                    && (id != ButtonId::DpiToggle || capabilities.dpi_gestures),
                is_default: binding == default,
                binding: binding_view(binding),
            })
        })
        .collect()
}

fn binding_view(mut binding: Binding) -> BindingView {
    if binding.is_gesture() {
        binding.fill_gesture_defaults();
    }
    match binding {
        Binding::Single(action) => BindingView::Single {
            action: action.into(),
        },
        Binding::Gesture(directions) => BindingView::Gesture {
            directions: directions
                .into_iter()
                .map(|(direction, action)| (direction, action.into()))
                .collect(),
        },
        other @ (Binding::LongPress(_) | Binding::WheelHold(_)) => BindingView::Advanced {
            action: other.click_action().into(),
        },
    }
}

/// The buttons behind one of Logitech's slot names.
fn slot_buttons(slot: &str) -> &'static [ButtonId] {
    match slot {
        "SLOT_NAME_MIDDLE_BUTTON" => &[ButtonId::MiddleClick],
        "SLOT_NAME_LEFT_SCROLL_BUTTON" | "SLOT_NAME_SCROLL_LEFT" => &[ButtonId::WheelTiltLeft],
        "SLOT_NAME_RIGHT_SCROLL_BUTTON" | "SLOT_NAME_SCROLL_RIGHT" => &[ButtonId::WheelTiltRight],
        "SLOT_NAME_BACK_BUTTON" => &[ButtonId::Back],
        "SLOT_NAME_FORWARD_BUTTON" => &[ButtonId::Forward],
        "SLOT_NAME_MODESHIFT_BUTTON"
        | "SLOT_NAME_DPI_BUTTON"
        | "SLOT_NAME_PRECISION_MODE_BUTTON"
        | "SLOT_NAME_CHANGE_POINTER_SPEED" => &[ButtonId::DpiToggle],
        "SLOT_NAME_GESTURE_BUTTON" => &[ButtonId::GestureButton],
        "SLOT_NAME_THUMBWHEEL" => &[ButtonId::ThumbwheelScrollUp, ButtonId::ThumbwheelScrollDown],
        // Logitech names the MX Master 4 haptic panel after its default action.
        "ASSIGNMENT_NAME_SHOW_RADIAL_MENU" => &[ButtonId::HapticPanel],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mouse_buttons(config: &Config, hotspots: &[Hotspot]) -> Vec<ButtonView> {
        let capabilities = Capabilities::presumed_from_kind(DeviceKind::Mouse);
        buttons(config, "mouse", hotspots, capabilities)
    }

    fn hotspot(slot: &str) -> Hotspot {
        Hotspot {
            slot: slot.into(),
            x: 0.0,
            y: 0.0,
        }
    }

    #[test]
    fn a_model_without_hotspots_still_lists_its_side_buttons() {
        let listed = mouse_buttons(&Config::ephemeral(), &[]);
        let ids: Vec<_> = listed.iter().map(|button| button.id).collect();
        assert!(ids.starts_with(&[ButtonId::MiddleClick, ButtonId::Back, ButtonId::Forward]));
        assert!(listed.iter().all(|button| button.is_default));
    }

    #[test]
    fn an_untouched_gesture_button_shows_all_its_directions() {
        let hotspots = [hotspot("SLOT_NAME_GESTURE_BUTTON")];
        let listed = mouse_buttons(&Config::ephemeral(), &hotspots);
        let [button] = listed.as_slice() else {
            panic!("expected one button, got {listed:?}");
        };
        assert!(button.is_default);
        let BindingView::Gesture { directions } = &button.binding else {
            panic!("expected gestures, got {:?}", button.binding);
        };
        assert_eq!(directions.len(), 5);
    }

    #[test]
    fn a_saved_binding_is_not_the_default() {
        let mut config = Config::ephemeral();
        config.set_binding("mouse", ButtonId::Back, Binding::Single(Action::Copy));
        let hotspots = [hotspot("SLOT_NAME_BACK_BUTTON")];
        let listed = mouse_buttons(&config, &hotspots);
        assert!(!listed[0].is_default);
        assert!(matches!(
            &listed[0].binding,
            BindingView::Single { action } if action.value == Action::Copy
        ));
    }
}
