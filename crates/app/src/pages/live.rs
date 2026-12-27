use aventas_core::model::MatchResult;
use aventas_core::recap::Recap;
use eframe::egui::{Sense, Ui, vec2};

use super::last_played;
use crate::format;
use crate::share::Subject;
use crate::state::{Action, Data, Page, Play};
use crate::theme::{self, EDGE, TEXT, WIN};
use crate::widgets::{Figure, figures, header, match_tiles, message, muted, primary, remote, secondary, section, text};

/// Riot offers no feed of the match being played, and its rules forbid looking
/// up opponents beforehand, so this follows the session one result at a time.
pub fn live(ui: &mut Ui, data: &Data, play: Play, now: i64, actions: &mut Vec<Action>) {
    header(ui, "Live", last_played(data, 1));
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
        ui.label(text(words, theme::semibold(24.0), TEXT));
    });
    remote(ui, &data.matches, actions, |ui, list, actions| {
        let Some(since) = play.since else {
            muted(ui, "Start the game and this page follows your session.");
            return;
        };
        section(ui, if play.running { "This session" } else { "Your last session" });
        let Some(recap) = Recap::since(&list.items, since) else {
            muted(ui, format!("Started at {}. No finished matches yet.", format::clock(since)));
            return;
        };
        let rr = recap
            .rr
            .map_or_else(|| "None".into(), |rr| format::signed(f64::from(rr), 0, "").unwrap_or_else(|| "0".into()));
        figures(
            ui,
            &[
                Figure::new("Won", recap.count(MatchResult::Victory).to_string()),
                Figure::new("Lost", recap.count(MatchResult::Defeat).to_string()),
                Figure::new("RR change", rr),
                Figure::new("K/D", format::ratio(recap.kd)),
                Figure::new("Combat score", format::int(recap.acs)),
            ],
        );
        ui.add_space(8.0);
        let shown: Vec<_> = list.items.iter().filter(|m| m.played_at >= since).collect();
        if let Some(game) = match_tiles(ui, &shown, now) {
            actions.push(Action::Go(Page::Match(game.id.clone())));
        }
        ui.add_space(8.0);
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
}
