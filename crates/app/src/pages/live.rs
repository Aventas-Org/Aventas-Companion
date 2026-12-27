use aventas_core::model::MatchResult;
use aventas_core::recap::Recap;
use eframe::egui::{Sense, Ui, vec2};

use super::{MATCH_COLUMNS, match_row};
use crate::state::{Action, Data, Page, Play};
use crate::theme::{self, EDGE, GOLD, TEXT};
use crate::widgets::{Figure, figures, header, message, muted, primary, remote, section, text};
use crate::{format, table};

/// Riot offers no feed of the match being played, and its rules forbid looking
/// up opponents beforehand, so this follows the session one result at a time.
pub fn live(ui: &mut Ui, data: &Data, play: Play, now: i64, actions: &mut Vec<Action>) {
    header(ui, "Live", |_| {});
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
        ui.painter().circle_filled(dot.center(), 6.0, if play.running { GOLD } else { EDGE });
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
        let rows: Vec<_> = shown.iter().map(|m| match_row(m, now)).collect();
        if let Some(index) = table::show(ui, "live", &MATCH_COLUMNS, None, &rows, true) {
            actions.push(Action::Go(Page::Match(shown[index].id.clone())));
        }
    });
    ui.add_space(16.0);
    muted(
        ui,
        "Each match appears here after it ends. Riot doesn't share a match while it's being played, \
         and doesn't let apps look up your opponents beforehand.",
    );
}
