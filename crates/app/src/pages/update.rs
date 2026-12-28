use aventas_core::update::Release;
use eframe::egui::{Align2, Area, Frame, Id, Order, ScrollArea, Stroke, Ui, vec2};

use crate::app::Update;
use crate::state::Action;
use crate::theme::{self, EDGE, NOTICE, PANEL, SOFT, TEXT};
use crate::widgets::{display, muted, primary, quiet, text};

/// The change log's list for a version.
pub fn whats_new(ui: &mut Ui, notes: &str, height: f32) {
    ScrollArea::vertical().max_height(height).show(ui, |ui| {
        for line in notes.lines().map(str::trim).filter(|line| !line.is_empty()) {
            let line = line.strip_prefix("- ").unwrap_or(line);
            ui.label(text(format!("\u{2022} {line}"), theme::body(14.0), SOFT));
        }
    });
}

/// Says a new version is out, in the corner so the page stays usable.
pub fn new_version(ui: &Ui, release: &Release, update: &Update, actions: &mut Vec<Action>) {
    Area::new(Id::unique("new-version"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_BOTTOM, vec2(-24.0, -24.0))
        .show(ui.ctx(), |ui| {
            Frame::popup(ui.style())
                .fill(PANEL)
                .stroke(Stroke::new(1.0, EDGE))
                .corner_radius(theme::CARD)
                .inner_margin(20)
                .show(ui, |ui| {
                    ui.set_width(320.0);
                    ui.label(display("New update", 22.0));
                    muted(ui, format!("Version {} is ready. You have {}.", release.version, aventas_core::VERSION));
                    if !release.notes.trim().is_empty() {
                        ui.add_space(6.0);
                        whats_new(ui, &release.notes, 160.0);
                    }
                    ui.add_space(10.0);
                    if let Update::Downloading = update {
                        ui.label(text("Downloading\u{2026}", theme::medium(14.0), TEXT));
                        muted(ui, "Companion will close, update and open again by itself.");
                        return;
                    }
                    let failed = if let Update::Failed(_, error) = update { Some(error) } else { None };
                    if let Some(error) = failed {
                        ui.label(text(error.to_string(), theme::body(14.0), NOTICE));
                        ui.add_space(4.0);
                    }
                    ui.horizontal(|ui| {
                        if primary(ui, if failed.is_some() { "Try again" } else { "Install now" }).clicked() {
                            actions.push(Action::InstallUpdate);
                        }
                        ui.add_space(8.0);
                        if quiet(ui, "Later").clicked() {
                            actions.push(Action::UpdateLater);
                        }
                    });
                });
        });
}
