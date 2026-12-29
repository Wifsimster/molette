//! Molette: a React settings app for the OpenLogi agent.
//!
//! The agent keeps owning the hardware and the input hook. This process only
//! speaks its IPC, edits the shared `config.toml`, and drives webcams,
//! Lightspeed headsets and an AULA keyboard, which the agent leaves alone.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod assets;
mod camera;
mod commands;
mod error;
mod headset;
mod keyboard;
mod view;

use tauri::Manager;

fn main() {
    openlogi_core::logging::init_stderr();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .manage(agent::AgentLink::default())
        .manage(assets::Downloads::default())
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
            commands::set_gesture_mode,
            commands::set_gesture,
            commands::remove_profile,
            commands::set_device_name,
            commands::set_device_enabled,
            commands::read_hosts,
            commands::switch_host,
            commands::set_settings,
            commands::list_cameras,
            commands::read_camera,
            commands::set_camera,
            commands::reset_camera,
            commands::list_headsets,
            commands::read_headset,
            commands::set_headset_sidetone,
            commands::set_headset_sleep,
            commands::list_keyboards,
            commands::read_keyboard,
            commands::update_keyboard,
        ])
        .setup(|app| {
            tauri::async_runtime::spawn(agent::run(app.handle().clone()));
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = app {
        tracing::error!(%error, "Molette stopped");
    }
}
