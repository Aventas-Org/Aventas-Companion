//! One function per screen. Each reads state and pushes `Action`s.

mod breakdown;
mod match_detail;
mod matches;
mod overview;
mod players;
mod progress;
mod settings;
mod sign_in;

pub use breakdown::{agents, maps};
pub use match_detail::match_detail;
pub use matches::matches;
pub use overview::overview;
pub use players::{player, players};
pub use progress::progress;
pub use settings::settings;
pub use sign_in::{SignIn, sign_in};

use aventas_core::model::Match;

use crate::format;
use crate::table::{Cell, Column, left, right};
use crate::widgets::result_color;

pub(crate) const MATCH_COLUMNS: [Column; 9] = [
    left("Result", 0.95),
    right("Score", 1.0),
    left("Map", 1.5),
    left("Agent", 1.5),
    right("K/D/A", 1.15),
    right("Combat score", 1.05),
    right("Headshots", 1.25),
    right("RR", 0.65),
    right("Played", 1.95),
];

pub(crate) fn match_row(game: &Match, now: i64) -> Vec<Cell> {
    let rr = match game.rr_change {
        Some(change) if game.mode == "competitive" => {
            format::signed(f64::from(change), 0, "").unwrap_or_else(|| "0".into())
        }
        _ => String::new(),
    };
    vec![
        Cell::Marked(format::result(game.result), result_color(game.result)),
        Cell::Number(format::score(game)),
        Cell::Map(game.map.clone()),
        Cell::Agent(game.agent.clone()),
        Cell::Number(format!("{}/{}/{}", game.kills, game.deaths, game.assists)),
        Cell::Number(format::int(game.acs)),
        Cell::Number(format::percent(game.headshot_percent)),
        Cell::Number(rr),
        Cell::Muted(format::day(game.played_at, now)),
    ]
}
