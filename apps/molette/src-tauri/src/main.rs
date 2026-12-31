//! Molette: the settings app.
//!
//! The agent keeps owning the hardware and the input hook. This process only
//! speaks its IPC, edits the shared `config.toml`, and drives webcams,
//! headsets, microphones and an AULA keyboard, which the agent leaves alone.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod alerts;
mod assets;
mod audio;
mod bluetooth;
mod camera;
mod commands;
mod error;
mod frame;
mod headset;
mod import;
mod keyboard;
mod mcp;
mod presenter;
mod recorder;
mod update;
mod view;

use tauri::{AppHandle, Manager, RunEvent, WebviewWindowBuilder};

/// The argument of a run without a window.
pub const BACKGROUND_ARG: &str = "--background";

fn main() {
    molette_core::logging::init_stderr();
    import::run();
    let serves_assistant = std::env::args().any(|arg| arg == mcp::ARG);
    let mut builder = tauri::Builder::default();
    // Each assistant starts its own server, beside the app.
    if !serves_assistant {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if in_background(args) {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { check(&app).await });
            } else {
                show_window(app);
            }
        }));
    }
    let app = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(agent::AgentLink::default())
        .manage(update::Updates::default())
        .manage(alerts::Alerts::default())
        .manage(commands::ConfigEdits::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::action_catalog,
            commands::device_render,
            commands::model_render,
            commands::read_dpi,
            commands::set_dpi,
            commands::set_dpi_presets,
            commands::read_wheel,
            commands::set_wheel,
            commands::set_scroll,
            commands::set_binding,
            commands::claim_keys,
            commands::set_gesture_mode,
            commands::set_gesture,
            commands::remove_profile,
            commands::set_device_name,
            commands::set_device_enabled,
            commands::read_hosts,
            commands::switch_host,
            commands::set_settings,
            commands::try_battery_alert,
            commands::battery_alerts,
            commands::dismiss_battery_alerts,
            commands::mcp_config,
            commands::check_update,
            commands::install_update,
            commands::list_cameras,
            commands::read_camera,
            commands::set_camera,
            commands::reset_camera,
            commands::list_headsets,
            commands::read_headset,
            commands::set_headset_sidetone,
            commands::set_headset_sleep,
            commands::list_microphones,
            commands::named_render,
            commands::read_audio,
            commands::set_audio_volume,
            commands::set_audio_muted,
            commands::set_audio_default,
            commands::watch_microphone,
            commands::unwatch_microphone,
            commands::list_presenters,
            commands::set_presenter_button,
            commands::set_presenter_app,
            commands::list_keyboards,
            commands::read_keyboard,
            commands::update_keyboard,
        ])
        .setup(move |app| {
            let app = app.handle().clone();
            if serves_assistant {
                tauri::async_runtime::spawn(mcp::run(app));
            } else if in_background(std::env::args()) {
                tauri::async_runtime::spawn(run_in_background(app));
            } else {
                show_window(&app);
                tauri::async_runtime::spawn(async move { check(&app).await });
            }
            Ok(())
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|app, event| {
            // The last window closed; `code` is set when Molette itself leaves.
            if let RunEvent::ExitRequested { code: None, .. } = event {
                update::install_unattended(app);
            }
        }),
        Err(error) => tracing::error!(%error, "Molette could not start"),
    }
}

fn in_background(args: impl IntoIterator<Item = String>) -> bool {
    args.into_iter().any(|arg| arg == BACKGROUND_ARG)
}

/// What each run looks after, with or without a window.
async fn check(app: &AppHandle) {
    alerts::check(app).await;
    update::check(app).await;
}

/// Bring the window to the front, opening it if this process had none yet.
fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let Some(config) = app.config().app.windows.first() else {
        return;
    };
    match WebviewWindowBuilder::from_config(app, config).and_then(WebviewWindowBuilder::build) {
        Ok(window) => {
            frame::blend(&window);
            drop(tauri::async_runtime::spawn(agent::run(app.clone())));
        }
        Err(error) => tracing::error!(%error, "could not open the window"),
    }
}

async fn run_in_background(app: AppHandle) {
    agent::ensure_running().await;
    check(&app).await;
    // An open window, the app's or an alert, keeps this process until it closes.
    if app.webview_windows().is_empty() {
        update::install_unattended(&app);
        app.exit(0);
    }
}
