//! The one error shape every command returns to the web view.

use openlogi_core::config::ConfigError;
use openlogi_core::hid::WriteError;
use serde::Serialize;

/// `code` is what the UI translates; `message` is the technical detail.
#[derive(Debug, Clone, Serialize)]
pub struct AppError {
    pub code: &'static str,
    pub message: String,
}

impl AppError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn agent_unavailable() -> Self {
        Self::new("agent_unavailable", "the background agent is not connected")
    }

    pub fn device_not_found() -> Self {
        Self::new("device_not_found", "the device is not connected")
    }
}

impl From<WriteError> for AppError {
    fn from(error: WriteError) -> Self {
        let code = match &error {
            WriteError::AgentUnavailable => "agent_unavailable",
            WriteError::DeviceNotFound
            | WriteError::DeviceUnreachable { .. }
            | WriteError::RequestTimedOut { .. } => "device_not_found",
            WriteError::FeatureUnsupported { .. } => "unsupported",
            _ => "device_error",
        };
        Self::new(code, error.to_string())
    }
}

impl From<ConfigError> for AppError {
    fn from(error: ConfigError) -> Self {
        let code = match &error {
            ConfigError::Conflict { .. } => "config_conflict",
            _ => "config_error",
        };
        Self::new(code, error.to_string())
    }
}

impl From<tarpc::client::RpcError> for AppError {
    fn from(error: tarpc::client::RpcError) -> Self {
        Self::new("agent_unavailable", error.to_string())
    }
}
