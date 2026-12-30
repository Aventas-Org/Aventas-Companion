use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{Color32, ColorImage, Frame, Id, Image, Label, Modal, Sense, TextureHandle, Ui, vec2};

use crate::share::{Card, SIZE};
use crate::stage;
use crate::state::Action;
use crate::theme::{self, BG, NOTICE, SOFT};
use crate::widgets::{display, muted, primary, quiet, secondary, text};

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
    let height = (room.y - 120.0).min(SIZE.y);
    let size = vec2(height * SIZE.x / SIZE.y, height);
    // The picture and what to do with it lie straight on the darkened app.
    let shown = Modal::new(Id::unique("share")).backdrop_color(BG.gamma_multiply(0.86)).frame(Frame::NONE).show(
        ui.ctx(),
        |ui| {
            ui.horizontal(|ui| {
                let (place, _) = ui.allocate_exact_size(size, Sense::hover());
                match &sharing.picture {
                    Picture::Ready(texture, _) => {
                        stage::glow(ui, place.center(), size * 0.85, stage::light(ui), 0.5);
                        ui.put(
                            place,
                            Image::new(texture)
                                .fit_to_exact_size(size)
                                .corner_radius(theme::CARD)
                                .alt_text("Picture to share"),
                        );
                    }
                    Picture::Drawing => {
                        ui.painter().rect_filled(place, theme::CARD, Color32::from_white_alpha(14));
                        ui.put(place, Label::new(text("Drawing your picture\u{2026}", theme::body(14.0), SOFT)));
                    }
                    Picture::Failed => _ = ui.painter().rect_filled(place, theme::CARD, Color32::from_white_alpha(14)),
                }
                ui.add_space(40.0);
                ui.vertical(|ui| {
                    ui.set_width(300.0);
                    ui.add_space(size.y * 0.24);
                    choices(ui, sharing, actions);
                });
            });
        },
    );
    if shown.should_close() {
        actions.push(Action::StopSharing);
    }
}

fn choices(ui: &mut Ui, sharing: &Sharing, actions: &mut Vec<Action>) {
    match sharing.picture {
        Picture::Failed => {
            ui.label(display("The picture couldn't be drawn.", 34.0));
            muted(ui, "Close this and try again. If it keeps happening, restart Companion.");
        }
        Picture::Ready(..) => _ = ui.label(display("Ready to post", 48.0)),
        Picture::Drawing => {}
    }
    ui.add_space(12.0);
    if matches!(sharing.picture, Picture::Ready(..)) {
        ui.horizontal(|ui| {
            if primary(ui, "Copy picture").clicked() {
                actions.push(Action::CopyPicture);
            }
            if secondary(ui, "Save picture").clicked() {
                actions.push(Action::SavePicture);
            }
        });
        ui.add_space(4.0);
    }
    if quiet(ui, "Stop sharing").clicked() {
        actions.push(Action::StopSharing);
    }
    ui.add_space(8.0);
    match &sharing.note {
        Some(Note::Copied) => _ = muted(ui, "Copied. Paste it into Discord or anywhere else."),
        Some(Note::Saved(path)) => {
            muted(ui, "Saved to your Pictures folder.");
            if quiet(ui, "Show it").clicked() {
                actions.push(Action::ShowFile(path.clone()));
            }
        }
        Some(Note::NotSaved) => {
            let words = "Windows didn't let Companion save the picture. Copy it instead.";
            ui.label(text(words, theme::body(14.0), NOTICE));
        }
        None => {}
    }
}
