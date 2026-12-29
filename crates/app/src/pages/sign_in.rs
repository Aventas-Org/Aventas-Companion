use eframe::egui::{Align, Color32, CornerRadius, Layout, Rect, Ui, pos2, vec2};

use crate::art;
use crate::stage::{glow, motes, sway};
use crate::state::Action;
use crate::theme::{self, NOTICE, SOFT, TEXT};
use crate::widgets::{display, primary, quiet, secondary, text};

/// Where browser sign-in has got to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SignIn {
    #[default]
    Idle,
    WaitingForBrowser,
    Finishing,
}

pub fn sign_in(
    ui: &mut Ui,
    logo: &eframe::egui::TextureHandle,
    stage: SignIn,
    notice: Option<&str>,
    actions: &mut Vec<Action>,
) {
    let room = ui.max_rect();
    art::map_splash(ui, room, "Ascent", CornerRadius::ZERO);
    ui.painter().rect_filled(room, 0, theme::BG.gamma_multiply(0.36));
    let words = room.with_max_x(room.left() + room.width() * 0.7);
    art::wash(ui, words, theme::BG.gamma_multiply(0.95), Color32::TRANSPARENT);
    let stage_area = Rect::from_min_max(pos2(room.left() + room.width() * 0.55, room.top()), room.max);
    let figure = Rect::from_min_max(stage_area.min + vec2(0.0, room.height() * 0.07), stage_area.max);
    let light = art::agent_light(ui, "Jett");
    let behind = pos2(figure.center().x, room.top() + room.height() * 0.42) + sway(ui) * -10.0;
    glow(ui, behind, vec2(room.width() * 0.42, room.height() * 0.62), light, 0.6);
    motes(ui, stage_area, light);
    art::agent_portrait(ui, figure, "Jett", 1.45, CornerRadius::ZERO);
    ui.add_space((ui.available_height() * 0.24).max(24.0));
    ui.horizontal(|ui| {
        ui.add_space((ui.available_width() * 0.08).min(140.0));
        ui.allocate_ui_with_layout(vec2(560.0, 460.0), Layout::top_down(Align::Min), |ui| {
            ui.add(eframe::egui::Image::new(logo).fit_to_exact_size(vec2(66.0, 44.0)));
            ui.add_space(20.0);
            ui.label(display("Know how you're really playing", 72.0));
            ui.add_space(6.0);
            ui.set_max_width(460.0);
            ui.label(text(
                "Your VALORANT matches, agents, maps and rank in one window that stays out of the way while you play.",
                theme::body(16.0),
                SOFT,
            ));
            ui.add_space(20.0);
            match stage {
                SignIn::Idle => {
                    ui.label(text("Sign in with your Aventas account to see your stats.", theme::medium(15.0), TEXT));
                    ui.add_space(4.0);
                    ui.label(text(
                        "Your browser opens aventasgaming.com, then brings you back here. The app never sees your password.",
                        theme::body(14.0),
                        SOFT,
                    ));
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if primary(ui, "Sign in with browser").clicked() {
                            actions.push(Action::SignIn);
                        }
                        if quiet(ui, "View sample data").clicked() {
                            actions.push(Action::ViewSample);
                        }
                    });
                }
                SignIn::WaitingForBrowser => {
                    ui.label(text("Finish signing in on the page that just opened.", theme::medium(15.0), TEXT));
                    ui.add_space(4.0);
                    ui.label(text(
                        "On that page, choose Open Aventas Companion. If your browser asks for permission, allow it.",
                        theme::body(14.0),
                        SOFT,
                    ));
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if secondary(ui, "Open the page again").clicked() {
                            actions.push(Action::OpenBrowserAgain);
                        }
                        if quiet(ui, "Cancel").clicked() {
                            actions.push(Action::CancelSignIn);
                        }
                    });
                }
                SignIn::Finishing => {
                    ui.label(text("Signing you in\u{2026}", theme::medium(15.0), TEXT));
                }
            }
            if let Some(notice) = notice {
                ui.add_space(12.0);
                ui.label(text(notice, theme::body(14.0), NOTICE));
            }
        });
    });
}
