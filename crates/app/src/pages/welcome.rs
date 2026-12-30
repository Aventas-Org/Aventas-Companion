use aventas_core::goals::{Goal, Kind};
use aventas_core::settings::Settings;
use eframe::egui::{Align, Layout, ScrollArea, Ui, vec2};

use super::goals::add;
use super::settings::{discord, play, weekly};
use crate::chrome::MARGIN;
use crate::state::{Action, Data, View};
use crate::theme::{self, MUTED, NOTICE, SOFT};
use crate::widgets::{Scene, display, primary, quiet, set, switch, text};

const WIDTH: f32 = 600.0;

/// What a member sees once, right after signing in for the first time.
pub fn welcome(
    ui: &mut Ui,
    data: &Data,
    settings: &mut Settings,
    view: &mut View,
    notice: Option<&str>,
    now: i64,
    actions: &mut Vec<Action>,
) {
    let room = ui.max_rect();
    // A new face for each step.
    let agent = if view.welcome_goal { "Raze" } else { "Omen" };
    set(ui, Scene { map: Some("Ascent"), agent: Some(agent) });
    // Goals need a competitive match to start from, which new members lack.
    let measured = match (&data.dashboard.data, &data.matches.data) {
        (Some(dashboard), Some(list)) => {
            let rank = &dashboard.player.current_rank;
            Kind::Rank.measure(rank, &list.items).map(|_| (rank, list.items.as_slice()))
        }
        _ => None,
    };
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.add_space((room.height() * 0.11).max(84.0));
        ui.horizontal(|ui| {
            ui.add_space(MARGIN);
            ui.allocate_ui_with_layout(vec2(WIDTH, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(WIDTH);
                if let Some(notice) = notice {
                    ui.label(text(notice, theme::body(14.0), NOTICE));
                }
                match (view.welcome_goal, measured) {
                    (true, Some((rank, matches))) => {
                        ui.label(display("Pick something to aim for", 64.0));
                        ui.label(text(
                            "Companion tracks it from your matches. You can change it any time under Goals.",
                            theme::body(16.0),
                            SOFT,
                        ));
                        let goals: &[Goal] = &settings.goals;
                        add(ui, goals, &mut view.goal, rank, matches, now, actions);
                        ui.add_space(20.0);
                        let done = if goals.is_empty() { "Skip for now" } else { "Open Companion" };
                        if goals.is_empty() {
                            if quiet(ui, done).clicked() {
                                actions.push(Action::FinishWelcome);
                            }
                        } else if primary(ui, done).clicked() {
                            actions.push(Action::FinishWelcome);
                        }
                    }
                    _ => choices(ui, settings, measured.is_some(), actions),
                }
            });
        });
        ui.add_space(40.0);
    });
}

fn choices(ui: &mut Ui, settings: &mut Settings, more: bool, actions: &mut Vec<Action>) {
    ui.label(display("You're signed in", 64.0));
    ui.label(text("Choose what Companion does while you play.", theme::body(16.0), SOFT));
    ui.add_space(24.0);
    let mut changed = switch(
        ui,
        &mut settings.start_with_windows,
        "Start with Windows",
        "Opens quietly in the notification area when you sign in to Windows.",
    );
    changed |= play(ui, settings);
    changed |= weekly(ui, settings);
    changed |= discord(ui, settings);
    if changed {
        actions.push(Action::SettingsChanged);
    }
    ui.add_space(8.0);
    if more {
        if primary(ui, "Next").clicked() {
            actions.push(Action::ChooseFirstGoal);
        }
    } else if primary(ui, "Open Companion").clicked() {
        actions.push(Action::FinishWelcome);
    }
    ui.add_space(8.0);
    ui.label(text("You can change all of this later in Settings.", theme::body(13.0), MUTED));
}
