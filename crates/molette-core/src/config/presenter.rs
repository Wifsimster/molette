//! The `[presenter]` table: what a Norwii N76 presentation remote does.
//!
//! Its receiver is a plain keyboard, and Windows does not tell which keyboard
//! a key came from while it can still be withheld. So the front buttons are
//! only rebound in the applications listed here, with the receiver plugged in;
//! there, the same keys of any other keyboard are rebound too.
//!
//! The volume buttons can be told apart, so they are rebound everywhere and
//! leave other keyboards alone.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{Config, KeyModifiers, KeyTrigger};
use crate::app::profile_applies_to;
use crate::binding::Action;

/// USB identity of the N76's receiver: vendor, product.
pub const PRESENTER_RECEIVER: (u16, u16) = (0x3243, 0x0131);

/// A button of the remote, named after what is printed on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresenterButton {
    /// The screen symbol. Types Tab.
    Screen,
    /// The upward chevron. Types the up arrow.
    Up,
    /// The downward chevron. Types the down arrow.
    Down,
    /// Volume up, on the side.
    VolumeUp,
    /// Volume down, on the side.
    VolumeDown,
}

impl PresenterButton {
    /// Every button, from the top of the remote.
    pub const ALL: [Self; 5] = [
        Self::Screen,
        Self::Up,
        Self::Down,
        Self::VolumeUp,
        Self::VolumeDown,
    ];

    /// The key the button types, as the macOS virtual keycode that key events
    /// carry on every platform.
    #[must_use]
    pub const fn keycode(self) -> u16 {
        match self {
            Self::Screen => 0x30,
            Self::Up => 0x7E,
            Self::Down => 0x7D,
            Self::VolumeUp => 0x48,
            Self::VolumeDown => 0x49,
        }
    }

    /// Whether a press can be told from the same key of another keyboard.
    #[must_use]
    pub const fn is_recognisable(self) -> bool {
        matches!(self, Self::VolumeUp | Self::VolumeDown)
    }
}

/// The top-level `[presenter]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresenterConfig {
    /// What the rebound buttons do. The others keep their own key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bindings: BTreeMap<PresenterButton, Action>,
    /// The applications the front buttons are rebound in, keyed as per-app
    /// profiles are.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub apps: BTreeSet<String>,
}

impl PresenterConfig {
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Config {
    /// The keys to rebind while the receiver is plugged in and `app` is in
    /// front. Keys pressed with a modifier are left alone.
    pub fn presenter_keys<'a>(
        &'a self,
        app: Option<&str>,
    ) -> impl Iterator<Item = (KeyTrigger, Action)> + use<'a> {
        let applies = app.is_some_and(|app| {
            self.presenter
                .apps
                .iter()
                .any(|key| profile_applies_to(key, &self.apps, app))
        });
        self.presenter
            .bindings
            .iter()
            .filter(move |(button, _)| applies || button.is_recognisable())
            .map(|(button, action)| {
                let trigger = KeyTrigger {
                    keycode: button.keycode(),
                    modifiers: KeyModifiers::default(),
                };
                (trigger, action.clone())
            })
    }
}
