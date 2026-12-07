//! System tray icon, close-to-tray and launch-on-startup behaviour.
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager, WindowEvent};

/// Settings → "Minimize to system tray". On by default.
static CLOSE_TO_TRAY: AtomicBool = AtomicBool::new(true);

#[tauri::command]
pub fn set_close_to_tray(window: tauri::WebviewWindow, enabled: bool) -> Result<(), String> {
    crate::platform_api::require_main_window(&window)?;
    CLOSE_TO_TRAY.store(enabled, Ordering::Relaxed);
    Ok(())
}

/// Passed by the Windows startup entry so a login launch stays in the tray.
pub const STARTUP_ARG: &str = "--minimized";

pub fn launched_at_startup(args: &[String]) -> bool {
    args.iter().any(|arg| arg == STARTUP_ARG)
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Aventas", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Aventas Companion")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Closing the main window hides it to the tray (when enabled); Quit in the
/// tray always exits.
pub fn hide_on_close(window: &tauri::Window, event: &WindowEvent) {
    if window.label() != "main" { return; }
    if let WindowEvent::CloseRequested { api, .. } = event {
        if CLOSE_TO_TRAY.load(Ordering::Relaxed) {
            api.prevent_close();
            let _ = window.hide();
        } else {
            // The overlay window would otherwise keep the process alive.
            window.app_handle().exit(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_startup_launch() {
        assert!(launched_at_startup(&["app.exe".into(), STARTUP_ARG.into()]));
        assert!(!launched_at_startup(&["app.exe".into()]));
    }
}
