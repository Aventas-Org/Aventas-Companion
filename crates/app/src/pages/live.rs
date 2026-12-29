use aventas_core::model::MatchResult;
use aventas_core::recap::Recap;
use eframe::egui::{Align2, Sense, Ui, pos2, vec2};

use super::last_played;
use crate::format;
use crate::share::Subject;
use crate::state::{Action, Data, Page, Play};
use crate::theme::{self, EDGE, LOSS, SOFT, TEXT, WIN};
use crate::widgets::{
    Figure, display, figures, lane, match_tiles, message, muted, paint_fitted, primary, remote, secondary, set, text,
};

/// Riot offers no feed of the match being played, and its rules forbid looking
/// up opponents beforehand, so this follows the session one result at a time.
pub fn live(ui: &mut Ui, data: &Data, play: Play, now: i64, actions: &mut Vec<Action>) {
    // Whoever was played last, as the session left off.
    set(ui, last_played(data, 0));
    lane(ui, |ui| {
        if !play.watching && play.since.is_none() {
            message(
                ui,
                "Game detection is off",
                "Turn it on in Settings and this page follows your session while you play.",
                |ui| {
                    if primary(ui, "Open settings").clicked() {
                        actions.push(Action::Go(Page::Settings));
                    }
                },
            );
            return;
        }
        ui.horizontal(|ui| {
            let (dot, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 6.0, if play.running { WIN } else { EDGE });
            let words = if play.running { "VALORANT is open" } else { "VALORANT isn't open" };
            ui.label(text(words, theme::semibold(16.0), TEXT));
        });
        ui.add_space(6.0);
        remote(ui, &data.matches, actions, |ui, list, actions| {
            let Some(since) = play.since else {
                ui.label(display("Ready when you are", 76.0));
                ui.label(text("Start the game and this page follows your session.", theme::body(16.0), SOFT));
                return;
            };
            ui.label(display(if play.running { "This session" } else { "Your last session" }, 40.0));
            let Some(recap) = Recap::since(&list.items, since) else {
                ui.add_space(4.0);
                let words = format!("Started at {}. No finished matches yet.", format::clock(since));
                ui.label(text(words, theme::body(16.0), SOFT));
                return;
            };
            session(ui, &recap);
            ui.add_space(20.0);
            let shown: Vec<_> = list.items.iter().filter(|m| m.played_at >= since).collect();
            if let Some(game) = match_tiles(ui, &shown, now) {
                actions.push(Action::Go(Page::Match(game.id.clone())));
            }
            ui.add_space(12.0);
            if secondary(ui, "Share this session").clicked() {
                actions.push(Action::Share(Subject::Recap(Box::new(recap))));
            }
        });
        ui.add_space(16.0);
        muted(
            ui,
            "Each match appears here after it ends. Riot doesn't share a match while it's being played, \
             and doesn't let apps look up your opponents beforehand.",
        );
    });
}

/// What the session was worth, as the one thing to see from across the room.
fn session(ui: &mut Ui, recap: &Recap) {
    let (value, unit, color) = match recap.rr {
        Some(rr) => {
            let words = format::signed(f64::from(rr), 0, "").unwrap_or_else(|| "0".into());
            (words, "RR", if rr < 0 { LOSS } else { WIN })
        }
        None => (format::ratio(recap.kd), "K/D", TEXT),
    };
    let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), 172.0), Sense::hover());
    let at = pos2(area.left() - 4.0, area.center().y);
    let number = paint_fitted(ui, at, Align2::LEFT_CENTER, &value, 200.0, area.width() - 90.0, color);
    let beside = number.right_bottom() + vec2(10.0, -34.0);
    paint_fitted(ui, beside, Align2::LEFT_BOTTOM, unit, 40.0, 90.0, color);
    let label = if recap.rr.is_some() { "RR change" } else { "K/D" };
    response.widget_info(|| {
        let words = format!("{label}: {value}");
        eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Label, true, words)
    });
    figures(
        ui,
        &[
            Figure::new("Won", recap.count(MatchResult::Victory).to_string()),
            Figure::new("Lost", recap.count(MatchResult::Defeat).to_string()),
            Figure::new("K/D", format::ratio(recap.kd)),
            Figure::new("Combat score", format::int(recap.acs)),
        ],
    );
}
