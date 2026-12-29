//! The small window that offers a new version while Companion is out of sight.

use eframe::egui::{Color32, Rect, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};

use crate::pages::whats_new;
use crate::theme::{self, BG, EDGE, SOFT, TEXT};
use crate::widgets::{primary, quiet, text};
use crate::{art, platform, popup, stage};

pub const SIZE: [f32; 2] = [520.0, 290.0];
const STAY: f64 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Install,
    Later,
}

pub fn draw(ui: &mut Ui, version: &str, notes: &str) -> Option<Choice> {
    let mut choice = None;
    let all = ui.max_rect();
    let light = art::agent_light(ui, "Jett");
    let middle = all.right() - 96.0;
    stage::glow(ui, pos2(middle, all.top() + 120.0), vec2(260.0, 220.0), light, 0.65);
    art::agent_figure(ui, all, "Jett", middle, all.top() + 14.0, 500.0, 1.0);
    let words = all.with_max_x(all.right() - 110.0);
    art::wash(ui, words.with_min_x(all.center().x - 40.0), BG, Color32::TRANSPARENT);
    ui.painter().rect_filled(all.with_min_y(all.bottom() - 3.0), 0, light);
    ui.painter().rect_stroke(all, 0, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    let inside = all.shrink(20.0);
    // The buttons keep their place, however long the list is.
    let (above, buttons) = inside.split_top_bottom_at_y(inside.bottom() - 40.0);

    let top =
        &mut ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(above.min, above.size() - vec2(190.0, 12.0))));
    top.spacing_mut().item_spacing.y = 6.0;
    top.label(text("New update", theme::poster(34.0), TEXT));
    top.label(text(
        format!("Version {version} is ready. You have {}.", aventas_core::VERSION),
        theme::body(14.0),
        SOFT,
    ));
    top.add_space(4.0);
    let room = top.available_height();
    whats_new(top, notes, room);

    ui.new_child(UiBuilder::new().max_rect(buttons)).horizontal(|ui| {
        if primary(ui, "Install now").clicked() {
            choice = Some(Choice::Install);
        }
        ui.add_space(8.0);
        if quiet(ui, "Later").clicked() {
            choice = Some(Choice::Later);
        }
    });
    choice
}

pub fn open(version: String, notes: String) -> eframe::Result {
    popup::open("Aventas Companion update", SIZE, STAY, move |ui| {
        platform::tell(match draw(ui, &version, &notes)? {
            Choice::Install => platform::INSTALL,
            Choice::Later => platform::LATER,
        });
        Some(())
    })
}
