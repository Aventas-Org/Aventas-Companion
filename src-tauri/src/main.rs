// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cache;
mod network_probe;
mod overlay;
mod process;
mod platform_api;
mod system_metrics;
mod tray;

use overlay::{set_overlay_click_through, set_overlay_visible};
use process::ValorantProcessResponse;
use tauri::Manager;

/// Checks whether the VALORANT game process is running.
#[tauri::command]
fn check_valorant_process(window: tauri::WebviewWindow) -> Result<ValorantProcessResponse, String> {
    platform_api::require_main_window(&window)?;
    Ok(process::check_valorant_process())
}

fn main() {
    tauri::Builder::default()
        // Must be first: a second launch focuses the running app instead.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_main(app)))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![tray::STARTUP_ARG]),
        ))
        .manage(platform_api::ApiState::new())
        .manage(system_metrics::MetricSamples::default())
        .manage(network_probe::ProbeState::new())
        .invoke_handler(tauri::generate_handler![
            platform_api::fetch_public_tournaments,
            platform_api::fetch_public_tournament_detail,
            platform_api::open_official_tournament,
            platform_api::desktop_login,
            platform_api::desktop_account,
            platform_api::desktop_companion_data,
            platform_api::desktop_logout,
            platform_api::desktop_set_profile_visibility,
            platform_api::search_public_players,
            platform_api::fetch_public_player,
            check_valorant_process,
            tray::set_close_to_tray,
            system_metrics::read_system_metrics,
            network_probe::probe_aventas_connection,
            set_overlay_visible,
            set_overlay_click_through
        ])
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if let Ok(dir) = app.path().app_cache_dir() {
                app.state::<platform_api::ApiState>().set_cache_root(dir.join("companion"));
            }
            tray::build(app.handle())?;
            let args: Vec<String> = std::env::args().collect();
            if tray::launched_at_startup(&args) {
                if let Some(window) = app.get_webview_window("main") { let _ = window.hide(); }
            }
            Ok(())
        })
        .on_window_event(tray::hide_on_close)
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
