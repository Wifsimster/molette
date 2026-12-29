//! Compatibility re-exports for semantic keyboard-backlight types.
//!
//! The pure domain types live in `molette-core`; HID++ conversion and
//! transport remain in this crate's write layer.

pub use molette_core::hid::backlight::{
    BacklightChange, BacklightControls, BacklightDuration, BacklightDurationError, BacklightMode,
    BacklightState, BacklightStatus,
};
