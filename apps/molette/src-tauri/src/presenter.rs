//! The Norwii N76 presentation remote.
//!
//! Its receiver is a plain USB keyboard, so the agent does the rebinding; this
//! only finds the receiver and shows what `config.toml` holds for it.

use std::collections::BTreeSet;

use hidapi::HidApi;
use molette_core::config::{Config, PRESENTER_RECEIVER, PresenterButton, PresenterConfig};
use serde::Serialize;

use crate::error::AppError;
use crate::view::ActionView;

#[derive(Debug, Serialize)]
pub struct PresenterView {
    pub id: &'static str,
    pub name: &'static str,
    /// Whether the receiver is plugged in. The remote itself never says.
    pub online: bool,
    pub buttons: Vec<PresenterButtonView>,
    /// The applications the front buttons are rebound in.
    pub apps: BTreeSet<String>,
}

#[derive(Debug, Serialize)]
pub struct PresenterButtonView {
    pub id: PresenterButton,
    /// `None` while the button keeps its own key.
    pub action: Option<ActionView>,
}

/// The remote, if its receiver is plugged in or it has settings to edit.
pub fn list(config: &Config) -> Result<Vec<PresenterView>, AppError> {
    let (vendor, product) = PRESENTER_RECEIVER;
    let online = HidApi::new()?
        .device_list()
        .any(|device| (device.vendor_id(), device.product_id()) == (vendor, product));
    Ok(view(&config.presenter, online).into_iter().collect())
}

fn view(saved: &PresenterConfig, online: bool) -> Option<PresenterView> {
    (online || *saved != PresenterConfig::default()).then(|| PresenterView {
        id: "norwii-n76",
        name: "Norwii N76",
        online,
        buttons: PresenterButton::ALL
            .into_iter()
            .map(|id| PresenterButtonView {
                id,
                action: saved.bindings.get(&id).cloned().map(ActionView::from),
            })
            .collect(),
        apps: saved.apps.clone(),
    })
}

#[cfg(test)]
mod tests {
    use molette_core::binding::Action;

    use super::*;

    #[test]
    fn a_remote_never_seen_is_not_listed() {
        assert!(view(&PresenterConfig::default(), false).is_none());
        assert!(view(&PresenterConfig::default(), true).is_some());
    }

    #[test]
    fn an_unplugged_remote_keeps_its_settings_on_screen() {
        let mut saved = PresenterConfig::default();
        saved.bindings.insert(PresenterButton::Up, Action::Copy);
        let shown = view(&saved, false).expect("listed");
        assert!(!shown.online);
        let bound: Vec<_> = shown
            .buttons
            .iter()
            .filter(|button| button.action.is_some())
            .map(|button| button.id)
            .collect();
        assert_eq!(bound, [PresenterButton::Up]);
    }
}
