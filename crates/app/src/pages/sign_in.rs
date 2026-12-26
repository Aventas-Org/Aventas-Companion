use eframe::egui::{Align, Layout, Ui, vec2};

use crate::state::Action;
use crate::theme::{self, GOLD, MUTED, TEXT};
use crate::widgets::{primary, quiet, secondary, text};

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
    ui.add_space((ui.available_height() * 0.24).max(24.0));
    ui.horizontal(|ui| {
        ui.add_space((ui.available_width() * 0.12).min(140.0));
        ui.allocate_ui_with_layout(vec2(460.0, 420.0), Layout::top_down(Align::Min), |ui| {
            ui.add(eframe::egui::Image::new(logo).fit_to_exact_size(vec2(66.0, 44.0)));
            ui.add_space(20.0);
            ui.label(text("Know how you're really playing", theme::semibold(34.0), TEXT));
            ui.add_space(4.0);
            ui.label(text(
                "Your VALORANT matches, agents, maps and rank in one window that stays out of the way while you play.",
                theme::body(16.0),
                MUTED,
            ));
            ui.add_space(20.0);
            match stage {
                SignIn::Idle => {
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
                    ui.add_space(8.0);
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
                ui.label(text(notice, theme::body(14.0), GOLD));
            }
        });
    });
}
