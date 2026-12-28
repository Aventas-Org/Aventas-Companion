//! The small window that offers a new version while Companion is out of sight.

use eframe::egui::{Rect, Stroke, StrokeKind, Ui, UiBuilder, vec2};

use crate::pages::whats_new;
use crate::theme::{self, EDGE, SOFT, TEXT};
use crate::widgets::{primary, quiet, text};
use crate::{platform, popup};

pub const SIZE: [f32; 2] = [420.0, 260.0];
const STAY: f64 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Install,
    Later,
}

pub fn draw(ui: &mut Ui, version: &str, notes: &str) -> Option<Choice> {
    let mut choice = None;
    let all = ui.max_rect();
    ui.painter().rect_stroke(all, 0, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    let inside = all.shrink(20.0);
    // The buttons keep their place, however long the list is.
    let (above, buttons) = inside.split_top_bottom_at_y(inside.bottom() - 40.0);

    let top =
        &mut ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(above.min, above.size() - vec2(0.0, 12.0))));
    top.spacing_mut().item_spacing.y = 6.0;
    top.label(text("Aventas Companion update", theme::semibold(18.0), TEXT));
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
