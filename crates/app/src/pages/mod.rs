//! One function per screen. Each reads state and pushes `Action`s.

mod breakdown;
mod card;
mod compare;
mod goals;
mod grind;
mod insights;
mod live;
mod lobby;
mod match_detail;
mod matches;
mod overview;
mod players;
mod progress;
mod replay;
mod review;
mod settings;
mod share;
mod sign_in;
mod story;
mod update;
mod welcome;

pub use breakdown::{agents, maps};
pub use card::card;
pub use compare::compare;
pub use goals::goals;
pub use grind::grind_page;
pub use insights::all_insights;
pub use live::live;
pub use match_detail::match_detail;
pub use matches::matches;
pub use overview::overview;
pub use players::{player, players};
pub use progress::progress;
pub use settings::{Notes, settings};
pub use share::{Note, Picture, Sharing, sharing};
pub use sign_in::{SignIn, sign_in};
pub use story::{story, story_controls};
pub use update::{new_version, whats_new};
pub use welcome::welcome;

use aventas_core::model::{Match, MatchResult};

use crate::format;
use crate::state::Data;
use crate::table::{Cell, Column, left, right};
use crate::theme::{LOSS, MUTED, WIN};
use crate::widgets::{Scene, result_color};

/// A recent match to set behind a page that has no picture of its own. `turn`
/// counts back through the agents played, so pages can be told apart.
pub(crate) fn last_played(data: &Data, turn: usize) -> Scene<'_> {
    let listed = data.matches.data.as_ref().map(|list| list.items.as_slice());
    let games = listed.or_else(|| Some(data.dashboard.data.as_ref()?.recent_matches.as_slice()));
    let games = games.or_else(|| Some(data.progress.data.as_ref()?.series.as_slice())).unwrap_or_default();
    let mut found: Vec<&Match> = Vec::new();
    for game in games {
        if found.len() <= turn && found.iter().all(|f| f.agent != game.agent) {
            found.push(game);
        }
    }
    found.last().map_or_else(Scene::default, |g| Scene { map: Some(&g.map), agent: Some(&g.agent) })
}

pub(crate) const MATCH_COLUMNS: [Column; 8] = [
    left("Match", 3.1),
    right("Score", 1.0),
    right("K/D/A", 1.2),
    right("K/D", 0.8),
    right("Combat score", 1.05),
    right("Headshots", 1.25),
    right("RR", 0.75),
    right("Played", 1.8),
];

pub(crate) fn match_row(game: &Match, now: i64) -> Vec<Cell> {
    let rr = match game.rr_change {
        Some(change) if game.mode == "competitive" => {
            let words = format::signed(f64::from(change), 0, "").unwrap_or_else(|| "0".into());
            Cell::Tinted(words, if change < 0 { LOSS } else { WIN })
        }
        _ => Cell::Muted("\u{2013}".into()),
    };
    let score = match game.result {
        MatchResult::Other => MUTED,
        result => result_color(result),
    };
    vec![
        Cell::Game { map: game.map.clone(), agent: game.agent.clone(), result: game.result, mode: game.mode.clone() },
        Cell::Tinted(format::score(game), score),
        Cell::Number(format!("{}/{}/{}", game.kills, game.deaths, game.assists)),
        Cell::Number(format::ratio(game.kd())),
        Cell::Number(format::int(game.acs)),
        Cell::Number(format::percent(game.headshot_percent)),
        rr,
        Cell::Muted(format::day(game.played_at, now)),
    ]
}
