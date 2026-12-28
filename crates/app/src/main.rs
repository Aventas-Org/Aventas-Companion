#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use aventas_companion::app::App;
use aventas_companion::platform::{EXAMPLE_FLAG, Launch, RECAP_FLAG, TRAY_FLAG, UPDATE_FLAG, claim};
use aventas_companion::{recap, update_window};
use aventas_core::auth::is_app_link;
use aventas_core::recap::Recap;
use eframe::egui::{IconData, ViewportBuilder};

fn icon() -> Option<IconData> {
    let image = image::load_from_memory(include_bytes!("../assets/icon-256.png")).ok()?.to_rgba8();
    let (width, height) = image.dimensions();
    Some(IconData { rgba: image.into_raw(), width, height })
}

fn main() -> eframe::Result {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some(EXAMPLE_FLAG) => return recap::open(Recap::example()),
        Some(RECAP_FLAG) => {
            let recap = arguments.get(1).and_then(|json| serde_json::from_str(json).ok());
            return recap.map_or(Ok(()), recap::open);
        }
        Some(UPDATE_FLAG) => {
            let mut rest = arguments.into_iter().skip(1);
            let Some(version) = rest.next() else { return Ok(()) };
            return update_window::open(version, rest.next().unwrap_or_default());
        }
        _ => {}
    }
    let link = arguments.iter().find(|a| is_app_link(a)).cloned();
    let Launch::First(inbox) = claim(link.as_deref()) else { return Ok(()) };

    let mut viewport = ViewportBuilder::default()
        .with_title("Aventas Companion")
        .with_app_id("AventasCompanion")
        .with_inner_size([1240.0, 800.0])
        // The app draws its own window buttons.
        .with_decorations(false)
        .with_min_inner_size([1000.0, 640.0])
        .with_visible(!arguments.iter().any(|a| a == TRAY_FLAG));
    if let Some(icon) = icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    eframe::run_native(
        "Aventas Companion",
        options,
        Box::new(move |context| {
            let mut app = App::launch(&context.egui_ctx, context.wgpu_render_state.clone(), inbox);
            if let Some(link) = link {
                app.accept_link(&link);
            }
            Ok(Box::new(app))
        }),
    )
}
