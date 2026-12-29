//! Webcam controls. Cameras are USB video devices, not HID++ ones: they are
//! read and written from this process, exactly as OpenLogi does.

use openlogi_camera::{
    AutoToggle, Camera, CameraControl, ControlError, apply_settings, enumerate_cameras,
    read_camera_state, set_auto, set_control,
};
use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraView {
    pub id: String,
    pub key: String,
    pub name: String,
    pub model: String,
    pub max_resolution: Option<(u32, u32)>,
    pub max_fps: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct ControlView {
    pub name: &'static str,
    pub min: i32,
    pub max: i32,
    pub default: i32,
    pub value: i32,
    pub auto: Option<AutoView>,
}

#[derive(Debug, Serialize)]
pub struct AutoView {
    pub name: &'static str,
    pub on: bool,
}

impl From<ControlError> for AppError {
    fn from(error: ControlError) -> Self {
        let code = match error {
            ControlError::NotFound => "device_not_found",
            ControlError::Unsupported => "unsupported",
            _ => "device_error",
        };
        Self::new(code, error.to_string())
    }
}

impl From<Camera> for CameraView {
    fn from(camera: Camera) -> Self {
        Self {
            key: camera.config_key(),
            model: format!("{:04x}", camera.product_id),
            id: camera.unique_id,
            name: camera.name,
            max_resolution: camera.max_resolution,
            max_fps: camera.max_fps,
        }
    }
}

pub fn list() -> Vec<CameraView> {
    enumerate_cameras().into_iter().map(Into::into).collect()
}

pub fn controls(id: &str) -> Result<Vec<ControlView>, AppError> {
    let state = read_camera_state(id)?;
    Ok(state
        .controls
        .iter()
        .filter(|(_, range)| range.max > range.min)
        .map(|(control, range)| ControlView {
            name: control.name(),
            min: range.min,
            max: range.max,
            default: range.default,
            value: range.current,
            auto: control.auto_toggle().and_then(|toggle| {
                state
                    .autos
                    .iter()
                    .find(|(candidate, _)| *candidate == toggle)
                    .map(|(toggle, auto)| AutoView {
                        name: toggle.name(),
                        on: auto.current,
                    })
            }),
        })
        .collect())
}

/// One named setting, as `config.toml` stores it: a control's value or an auto
/// toggle as `0`/`1`.
pub fn write(id: &str, name: &str, value: i32) -> Result<(), AppError> {
    if let Some(control) = CameraControl::ALL.into_iter().find(|c| c.name() == name) {
        return Ok(set_control(id, control, value)?);
    }
    if let Some(toggle) = AutoToggle::ALL.into_iter().find(|t| t.name() == name) {
        return Ok(set_auto(id, toggle, value != 0)?);
    }
    Err(AppError::new(
        "unsupported",
        format!("unknown camera control {name}"),
    ))
}

/// Put every control back to the device's defaults; returns what was written.
pub fn reset(id: &str) -> Result<Vec<(&'static str, i32)>, AppError> {
    let state = read_camera_state(id)?;
    let autos: Vec<(AutoToggle, bool)> = state
        .autos
        .iter()
        .map(|(toggle, auto)| (*toggle, auto.default))
        .collect();
    let values: Vec<(CameraControl, i32)> = state
        .controls
        .iter()
        .filter(|(control, _)| !control.handed_to_auto(&autos))
        .map(|(control, range)| (*control, range.default))
        .collect();
    apply_settings(id, &autos, &values)?;
    Ok(autos
        .into_iter()
        .map(|(toggle, on)| (toggle.name(), i32::from(on)))
        .chain(
            values
                .into_iter()
                .map(|(control, value)| (control.name(), value)),
        )
        .collect())
}
