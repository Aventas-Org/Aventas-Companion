use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{ColorImage, Frame, Id, Modal, TextureHandle, Ui, vec2};

use crate::share::{Card, SIZE};
use crate::state::Action;
use crate::theme::{self, NOTICE, TEXT};
use crate::widgets::{muted, primary, quiet, secondary, text};

/// A card being shared, from asking for it to closing it again.
pub struct Sharing {
    pub card: Card,
    pub picture: Picture,
    pub note: Option<Note>,
}

pub enum Picture {
    Drawing,
    Ready(TextureHandle, Arc<ColorImage>),
    Failed,
}

pub enum Note {
    Copied,
    Saved(PathBuf),
    NotSaved,
}

pub fn sharing(ui: &Ui, sharing: &Sharing, actions: &mut Vec<Action>) {
    let room = ui.ctx().content_rect().size();
    let height = (room.y - 190.0).min(SIZE.y);
    let size = vec2(height * SIZE.x / SIZE.y, height);
    let shown = Modal::new(Id::unique("share"))
        .frame(Frame::popup(ui.style()).inner_margin(20).corner_radius(theme::CARD))
        .show(ui.ctx(), |ui| {
            ui.set_width(size.x.max(380.0));
            ui.label(text("Share", theme::semibold(20.0), TEXT));
            ui.add_space(4.0);
            ui.vertical_centered(|ui| match &sharing.picture {
                Picture::Ready(texture, _) => {
                    ui.add(
                        eframe::egui::Image::new(texture)
                            .fit_to_exact_size(size)
                            .corner_radius(theme::RADIUS)
                            .alt_text("Picture to share"),
                    );
                }
                Picture::Drawing => {
                    ui.add_space(size.y / 2.0);
                    muted(ui, "Drawing your picture\u{2026}");
                    ui.add_space(size.y / 2.0 - 24.0);
                }
                Picture::Failed => {
                    ui.add_space(40.0);
                    ui.label(text("The picture couldn't be drawn.", theme::medium(15.0), TEXT));
                    muted(ui, "Close this and try again. If it keeps happening, restart Companion.");
                    ui.add_space(40.0);
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if matches!(sharing.picture, Picture::Ready(..)) {
                    if primary(ui, "Copy picture").clicked() {
                        actions.push(Action::CopyPicture);
                    }
                    if secondary(ui, "Save picture").clicked() {
                        actions.push(Action::SavePicture);
                    }
                }
                if quiet(ui, "Stop sharing").clicked() {
                    actions.push(Action::StopSharing);
                }
            });
            match &sharing.note {
                Some(Note::Copied) => _ = muted(ui, "Copied. Paste it into Discord or anywhere else."),
                Some(Note::Saved(path)) => {
                    ui.horizontal(|ui| {
                        muted(ui, "Saved to your Pictures folder.");
                        if quiet(ui, "Show it").clicked() {
                            actions.push(Action::ShowFile(path.clone()));
                        }
                    });
                }
                Some(Note::NotSaved) => {
                    let words = "Windows didn't let Companion save the picture. Copy it instead.";
                    ui.label(text(words, theme::body(14.0), NOTICE));
                }
                None => {}
            }
        });
    if shown.should_close() {
        actions.push(Action::StopSharing);
    }
}
