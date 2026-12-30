//! One function per screen. Each reads state and pushes `Action`s.

mod breakdown;
mod card;
mod compare;
mod fights;
mod film;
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
mod riot;
mod settings;
mod share;
mod sign_in;
mod story;
mod teammates;
mod update;
mod weapons;
mod welcome;

pub use breakdown::{agents, maps};
pub use card::card;
pub use compare::compare;
pub use film::{DENSITY as FILM_DENSITY, RATE as FILM_RATE, Reel, SIZE as FILM_SIZE};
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
pub use teammates::teammates;
pub use update::{new_version, whats_new};
pub use weapons::weapons;
pub use welcome::welcome;

use aventas_core::model::Match;

use crate::state::Data;
use crate::widgets::Scene;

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
