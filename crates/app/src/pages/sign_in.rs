use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Ui, pos2, vec2};

use crate::stage::{glow, motes, sway};
use crate::state::Action;
use crate::theme::{self, NOTICE, SOFT, TEXT};
use crate::widgets::{arrive, display, primary, quiet, secondary, text};
use crate::{art, chrome};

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
    // Three to pick from, the nearest last so it stands in front.
    let away = sway(ui);
    let height = (room.height() * 1.34).max(860.0);
    let cast = [("Omen", 0.6, 0.12, 0.5), ("Raze", 0.93, 0.15, 0.55), ("Jett", 0.76, 0.07, 1.0)];
    let place = |across: f32, near: f32| egui::lerp(room.x_range(), across) + away.x * 14.0 * near;
    for (agent, across, _, near) in cast {
        let source = pos2(place(across, near), room.top() + room.height() * 0.42) - away * 10.0;
        glow(ui, source, vec2(room.width() * 0.26, room.height() * 0.6), art::agent_light(ui, agent), 0.55);
    }
    for (agent, across, drop, near) in cast {
        let shown = arrive(ui, ("sign-in", agent), 0.9);
        let top = room.top() + room.height() * drop + (1.0 - shown) * 60.0;
        art::agent_figure(ui, room, agent, place(across, near), top, height * (0.82 + 0.18 * near), shown);
    }
    motes(ui, room.with_min_x(room.center().x), art::agent_light(ui, "Jett"));
    // Dark enough to read on, whoever stands behind the words.
    let across = |t: f32| egui::lerp(room.x_range(), t);
    let (dark, clear) = (theme::BG.gamma_multiply(0.95), Color32::TRANSPARENT);
    ui.painter().rect_filled(room.with_max_x(across(0.36)), 0, dark);
    art::wash(ui, room.with_min_x(across(0.36)).with_max_x(across(0.72)), dark, clear);
    art::wash_down(ui, room.with_min_y(room.bottom() - room.height() * 0.3), clear, theme::BG.gamma_multiply(0.8));
    ui.add_space((ui.available_height() * 0.17).max(16.0));
    ui.horizontal(|ui| {
        ui.add_space(chrome::MARGIN);
        ui.allocate_ui_with_layout(vec2(640.0, 500.0), Layout::top_down(Align::Min), |ui| {
            ui.add(eframe::egui::Image::new(logo).fit_to_exact_size(vec2(66.0, 44.0)));
            ui.add_space(20.0);
            ui.label(display("Know how you're really playing", 84.0));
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
