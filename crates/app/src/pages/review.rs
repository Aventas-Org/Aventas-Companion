use aventas_core::model::{Match, Pro};
use aventas_core::review::{BASELINE, Context, Point, Review};
use aventas_core::{SITE, review};
use eframe::egui::{Align, Color32, Frame, Layout, Margin, OpenUrl, Ui};

use crate::format;
use crate::state::{Action, Data};
use crate::theme::{self, FIELD, LOSS, MUTED, SOFT, TEXT, WIN};
use crate::widgets::{display, muted, quiet, section, text};

/// How this match went by the player's own standards. The score is for
/// everyone; the reasons behind it come with Aventas Pro, as on the website.
pub fn match_review(ui: &mut Ui, data: &Data, game: &Match, actions: &mut Vec<Action>) {
    let Some(list) = &data.matches.data else { return };
    // The matches before the oldest one loaded are what this one needs.
    let Some(found) = review::review(&list.items, &game.id).filter(|r| r.sample == BASELINE || all_loaded(data)) else {
        if !all_loaded(data) {
            section(ui, "Match review");
            muted(ui, "This match is older than the ones loaded so far.");
            if ui.add_enabled_ui(!data.matches.loading, |ui| quiet(ui, "Load older matches")).inner.clicked() {
                actions.push(Action::LoadOlderMatches);
            }
        }
        return;
    };
    section(ui, "Match review");
    ui.horizontal(|ui| {
        ui.label(display(found.score.to_string(), 96.0));
        ui.label(display(found.grade.to_string(), 44.0).color(theme::accent(ui.ctx())));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(34.0);
            ui.label(text("Aventas Score", theme::semibold(16.0), TEXT));
            let beats = found.percentile.map_or_else(
                || "Your first match".into(),
                |share| format!("Better than {share}% of your earlier matches"),
            );
            ui.label(text(beats, theme::body(13.0), MUTED));
        });
    });
    ui.label(text(&found.verdict, theme::body(15.0), TEXT));
    ui.add_space(6.0);
    match (&data.pro.data, &data.pro.error) {
        (Some(Pro { active: true, .. }), _) => reasons(ui, &found, game),
        (Some(_), _) => locked(ui),
        (None, Some(_)) => _ = muted(ui, "Couldn't check your Aventas Pro status. Press F5 to try again."),
        (None, None) => {}
    }
}

fn all_loaded(data: &Data) -> bool {
    data.matches.data.as_ref().is_some_and(|list| list.items.len() >= list.total)
}

fn locked(ui: &mut Ui) {
    Frame::new().fill(Color32::from_white_alpha(20)).corner_radius(theme::CARD).inner_margin(Margin::same(16)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.label(text("See why with Aventas Pro", theme::semibold(15.0), TEXT));
            muted(ui, "What you did well, what to work on and a goal for your next match.");
            if quiet(ui, "About Aventas Pro").clicked() {
                ui.ctx().open_url(OpenUrl::new_tab(format!("{SITE}/tracker/pro")));
            }
        },
    );
}

fn reasons(ui: &mut Ui, found: &Review, game: &Match) {
    points(ui, "Did well", &found.strengths, true);
    points(ui, "Work on", &found.focus, false);
    for (name, context) in [(&game.agent, &found.on_agent), (&game.map, &found.on_map)] {
        if let Some(Context { games, win_rate, score }) = context {
            let matches = if *games == 1 { "match" } else { "matches" };
            let words = format!(
                "On {name} before this: {games} {matches}, {} won, average score {}.",
                format::percent(*win_rate),
                format::int(*score)
            );
            ui.label(text(words, theme::body(14.0), SOFT));
        }
    }
    ui.add_space(6.0);
    Frame::new().fill(theme::accent(ui.ctx())).corner_radius(theme::CARD).inner_margin(Margin::same(14)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(&found.goal, theme::semibold(14.0), FIELD));
        },
    );
    if found.sample > 0 {
        let note = format!("Compared with the {} before it.", plural(found.sample));
        ui.label(text(note, theme::body(13.0), MUTED));
    }
}

fn plural(matches: usize) -> String {
    if matches == 1 { "match".into() } else { format!("{matches} matches") }
}

fn points(ui: &mut Ui, name: &str, points: &[Point], good: bool) {
    if points.is_empty() {
        return;
    }
    ui.add_space(4.0);
    ui.label(text(name, theme::medium(14.0), MUTED));
    for point in points {
        ui.horizontal(|ui| {
            ui.label(text(point.label, theme::semibold(14.0), TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let change = format::signed(point.delta * 100.0, 0, "%").unwrap_or_default();
                ui.label(text(change, theme::number(14.0), if good { WIN } else { LOSS }));
            });
        });
        ui.label(text(point.note, theme::body(14.0), SOFT));
        ui.add_space(4.0);
    }
}
