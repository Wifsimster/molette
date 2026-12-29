//! Automatic updates from the GitHub releases.
//!
//! The agent runs `molette --background` every fifteen minutes. That process checks,
//! installs and leaves without ever opening a window. When the app is already
//! open, it takes the request over instead: it downloads the update and installs
//! it once the window closes, or at once if the user asks.

use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use molette_core::config::Config;
use molette_core::paths;
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::UpdaterExt;
use tracing::{info, warn};

use crate::error::AppError;
use crate::{BACKGROUND_ARG, agent};

const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(10);
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

type Error = Box<dyn std::error::Error + Send + Sync>;

struct Ready {
    version: String,
    installer: PathBuf,
}

#[derive(Default)]
pub struct Updates {
    ready: Mutex<Option<Ready>>,
    /// One check at a time.
    checking: tokio::sync::Mutex<()>,
}

impl Updates {
    fn with<T>(&self, f: impl FnOnce(&mut Option<Ready>) -> T) -> T {
        f(&mut self.ready.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The downloaded version, waiting to be installed.
    pub fn ready_version(&self) -> Option<String> {
        self.with(|ready| ready.as_ref().map(|ready| ready.version.clone()))
    }
}

/// Look for an update and download it, unless the user turned updates off.
pub async fn check(app: &AppHandle) {
    let enabled =
        Config::load_or_default().is_ok_and(|config| config.app_settings.auto_install_updates);
    if !enabled || !replaceable() {
        return;
    }
    let state = app.state::<Updates>();
    let Ok(_guard) = state.checking.try_lock() else {
        return;
    };
    if let Err(error) = download(app).await {
        warn!(%error, "could not check for updates");
    }
}

/// The same because the user asks, even with automatic updates off. Returns the
/// version ready to install, or `None` when this one is the latest.
pub async fn check_now(app: &AppHandle) -> Result<Option<String>, AppError> {
    if !replaceable() {
        return Err(AppError::new("not_installed", "no MSI installed this copy"));
    }
    let state = app.state::<Updates>();
    // A check already under way answers the question too: wait for it.
    let _guard = state.checking.lock().await;
    download(app)
        .await
        .map_err(|error| AppError::new("update_error", error.to_string()))?;
    Ok(state.ready_version())
}

/// A build that no MSI installed has nothing to replace.
fn replaceable() -> bool {
    tauri::utils::platform::bundle_type() == Some(BundleType::Msi)
}

/// The caller holds `Updates::checking`.
async fn download(app: &AppHandle) -> Result<(), Error> {
    let state = app.state::<Updates>();
    let updater = app.updater_builder().timeout(DOWNLOAD_TIMEOUT).build()?;
    let Some(update) = updater.check().await? else {
        return Ok(());
    };
    if state.ready_version().as_ref() == Some(&update.version) {
        return Ok(());
    }
    info!(version = %update.version, "downloading an update");
    // The signature is verified here.
    let bytes = update.download(|_, _| {}, || {}).await?;
    let installer = std::env::temp_dir().join(format!("Molette_{}.msi", update.version));
    fs::write(&installer, bytes)?;
    state.with(|ready| {
        *ready = Some(Ready {
            version: update.version,
            installer,
        });
    });
    agent::notify(app);
    Ok(())
}

/// Install the downloaded update, if any, without being asked. A version that
/// was already tried is left alone: installing it failed, and each attempt
/// interrupts the mouse settings.
pub fn install_unattended(app: &AppHandle) {
    let Some(version) = app.state::<Updates>().ready_version() else {
        return;
    };
    if attempted().is_some_and(|tried| tried == version) {
        warn!(version, "this update already failed to install");
        return;
    }
    install(app, &[BACKGROUND_ARG]);
}

/// Install the downloaded update and open the window again.
pub fn install_and_reopen(app: &AppHandle) {
    install(app, &[]);
}

fn install(app: &AppHandle, relaunch_args: &[&str]) {
    let Some(ready) = app.state::<Updates>().with(Option::take) else {
        return;
    };
    if let Err(error) = start_installer(&ready, relaunch_args) {
        warn!(%error, "could not start the installer");
        return;
    }
    info!(version = ready.version, "installing the update");
    app.exit(0);
}

/// Windows can only replace the files of stopped programs, so a detached shell
/// installs, then starts Molette again whether or not the installation worked.
fn start_installer(ready: &Ready, relaunch_args: &[&str]) -> Result<(), Error> {
    let exe = std::env::current_exe()?;
    if let Some(path) = attempt_file() {
        fs::write(path, &ready.version)?;
    }
    agent::stop();
    Command::new("cmd")
        .raw_arg(shell_line(
            &ready.installer.display().to_string(),
            &exe.display().to_string(),
            relaunch_args,
        ))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    Ok(())
}

fn shell_line(installer: &str, exe: &str, relaunch_args: &[&str]) -> String {
    format!(
        r#"/D /C "start "" /wait msiexec /i "{installer}" /quiet /norestart & start "" "{exe}" {}""#,
        relaunch_args.join(" ")
    )
}

fn attempt_file() -> Option<PathBuf> {
    Some(paths::data_dir().ok()?.join("update-attempt"))
}

fn attempted() -> Option<String> {
    fs::read_to_string(attempt_file()?).ok()
}

#[cfg(test)]
mod tests {
    use super::shell_line;

    #[test]
    fn paths_with_spaces_stay_quoted() {
        assert_eq!(
            shell_line(
                r"C:\T emp\M.msi",
                r"C:\App s\molette.exe",
                &["--background"]
            ),
            r#"/D /C "start "" /wait msiexec /i "C:\T emp\M.msi" /quiet /norestart & start "" "C:\App s\molette.exe" --background""#
        );
    }
}
