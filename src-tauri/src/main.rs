// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analytics;
mod cache;
mod network_probe;
mod crash;
mod live;
mod discord;
mod discord_ipc;
mod riot_agent;
mod overlay;
mod process;
mod platform_api;
mod system_metrics;
mod tray;

use overlay::{set_overlay_click_through, set_overlay_visible};
use process::ValorantProcessResponse;
use tauri::{Emitter, Manager};
use tauri_plugin_deep_link::DeepLinkExt;

/// Checks whether the VALORANT game process is running.
#[tauri::command]
fn check_valorant_process(window: tauri::WebviewWindow) -> Result<ValorantProcessResponse, String> {
    platform_api::require_main_window(&window)?;
    Ok(process::check_valorant_process())
}

/// aventas://auth links finish browser sign-in; the window is told either way.
fn handle_link(app: &tauri::AppHandle, link: String) {
    if platform_api::parse_auth_link(&link).is_none() { return; }
    tray::show_main(app);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<platform_api::ApiState>();
        let payload = match platform_api::complete_browser_login(&state, &link).await {
            Ok(account) => serde_json::json!({ "ok": true, "account": account }),
            Err(error) => serde_json::json!({ "ok": false, "error": error }),
        };
        let _ = app.emit_to("main", "browser-login", payload);
    });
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
            platform_api::desktop_browser_login_start,
            live::live_game_state,
            discord::discord_presence_status,
            discord::set_discord_presence,
            platform_api::desktop_account,
            platform_api::desktop_companion_data,
            platform_api::desktop_logout,
            platform_api::desktop_set_profile_visibility,
            platform_api::search_public_players,
            platform_api::fetch_public_player,
            check_valorant_process,
            tray::set_close_to_tray,
            crash::record_ui_error,
            crash::crash_reports,
            crash::clear_crash_reports,
            system_metrics::read_system_metrics,
            network_probe::probe_aventas_connection,
            set_overlay_visible,
            set_overlay_click_through,
            analytics::compute_match_stats_bundle
        ])
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            app.manage(discord::PresenceState::new(app.path().app_config_dir().ok().map(|p| p.join("discord-presence.json"))));
            discord::start(app.handle().clone());
            if let Ok(dir) = app.path().app_log_dir() {
                crash::install(dir.join("reports"));
            }
            if let Ok(dir) = app.path().app_cache_dir() {
                app.state::<platform_api::ApiState>().set_cache_root(dir.join("companion"));
            }
            tray::build(app.handle())?;
            #[cfg(debug_assertions)]
            let _ = app.deep_link().register_all();
            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() { handle_link(&handle, url.to_string()); }
            });
            if let Ok(Some(urls)) = app.deep_link().get_current() {
                for url in urls { handle_link(app.handle(), url.to_string()); }
            }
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
