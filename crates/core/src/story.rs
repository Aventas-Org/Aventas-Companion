//! What a player's matches add up to, told one fact at a time.

use crate::model::{Match, MatchResult, RankRef, RankSnapshot};
use crate::rank::ladder;

/// Fewer matches than this don't make a story yet.
pub const LEAST: usize = 5;
/// A map says something about a player after this many matches on it.
const KNOWN: u32 = 3;
/// Shorter runs of wins aren't worth a scene.
const RUN: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub name: String,
    pub games: u32,
    pub won: u32,
    pub lost: u32,
}

impl Record {
    fn win_share(&self) -> f64 {
        f64::from(self.won) / f64::from(self.games.max(1))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Climb {
    pub from: RankRef,
    pub to: RankRef,
    pub high: RankRef,
    /// When, and where on the ladder. Oldest first.
    pub points: Vec<(i64, f64)>,
}

/// One match in the row of all of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    pub result: MatchResult,
    pub acs: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Story {
    /// When the first match in it was played.
    pub since: i64,
    /// There are older matches that it leaves out.
    pub partial: bool,
    /// Oldest first.
    pub bars: Vec<Bar>,
    pub won: u32,
    pub lost: u32,
    pub kills: u32,
    /// The agent played most.
    pub agent: Record,
    pub map: Record,
    /// Whether `map` was chosen for its wins rather than for being played most.
    pub best_map: bool,
    pub climb: Option<Climb>,
    /// The highest combat score.
    pub best: Match,
    /// The longest run of wins, oldest first.
    pub run: Option<Vec<Match>>,
}

/// Most played first; ties go to the one played last.
fn records<'a>(games: &'a [Match], name: fn(&'a Match) -> &'a str) -> Vec<Record> {
    let mut found: Vec<Record> = Vec::new();
    for game in games {
        let place = found.iter().position(|r| r.name == name(game)).unwrap_or_else(|| {
            found.push(Record { name: name(game).into(), games: 0, won: 0, lost: 0 });
            found.len() - 1
        });
        let record = &mut found[place];
        record.games += 1;
        record.won += u32::from(game.result == MatchResult::Victory);
        record.lost += u32::from(game.result == MatchResult::Defeat);
    }
    found.sort_by_key(|r| std::cmp::Reverse(r.games));
    found
}

fn climb(history: &[RankSnapshot], since: i64) -> Option<Climb> {
    let known: Vec<_> = history.iter().filter(|s| s.at >= since).filter_map(|s| Some((s, ladder(&s.rank)?))).collect();
    let ((first, _), (last, _)) = (known.first()?, known.last()?);
    if known.len() < 3 {
        return None;
    }
    let (high, _) = known.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    Some(Climb {
        from: first.rank.clone(),
        to: last.rank.clone(),
        high: high.rank.clone(),
        points: known.iter().map(|(s, points)| (s.at, *points)).collect(),
    })
}

/// The longest run of wins; of two as long, the later one.
fn longest_run(games: &[Match]) -> Option<Vec<Match>> {
    let runs = games.split(|m| m.result != MatchResult::Victory).filter(|run| run.len() >= RUN);
    // `games` is newest first, and `max_by_key` keeps the last of equals.
    let longest = runs.rev().max_by_key(|run| run.len())?;
    Some(longest.iter().rev().cloned().collect())
}

impl Story {
    /// `games` are newest first, out of `total` the player has. `None` until
    /// there are [`LEAST`] of them.
    pub fn of(games: &[Match], total: usize, history: &[RankSnapshot]) -> Option<Self> {
        if games.len() < LEAST {
            return None;
        }
        let maps = records(games, |m| &m.map);
        let known = maps.iter().filter(|m| m.games >= KNOWN && m.won > m.lost);
        let best_map = known.max_by(|a, b| a.win_share().total_cmp(&b.win_share()).then(a.games.cmp(&b.games)));
        let count = |result| games.iter().filter(|m| m.result == result).count() as u32;
        let since = games.iter().map(|m| m.played_at).min()?;
        Some(Self {
            since,
            partial: total > games.len(),
            bars: games.iter().rev().map(|m| Bar { result: m.result, acs: m.acs }).collect(),
            won: count(MatchResult::Victory),
            lost: count(MatchResult::Defeat),
            kills: games.iter().map(|m| m.kills).sum(),
            agent: records(games, |m| &m.agent).swap_remove(0),
            map: best_map.unwrap_or(&maps[0]).clone(),
            best_map: best_map.is_some(),
            climb: climb(history, since),
            best: games.iter().max_by(|a, b| a.acs.total_cmp(&b.acs))?.clone(),
            run: longest_run(games),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{api::Api, demo::Demo, model::Period};

    #[test]
    fn every_fact_comes_from_the_matches() {
        let api = Api::new(Demo::default());
        let page = api.matches(0, 200).unwrap();
        let history = api.progress(Period::All).unwrap().rank_history;
        let games = &page.matches;
        let story = Story::of(games, page.total, &history).unwrap();
        assert_eq!((story.bars.len(), story.partial), (games.len(), false));
        assert_eq!(story.kills, games.iter().map(|m| m.kills).sum::<u32>());
        assert_eq!(story.agent.name, "Jett");
        assert_eq!(story.agent.games as usize, games.iter().filter(|m| m.agent == "Jett").count());
        assert!(story.best_map && story.map.games >= KNOWN && story.map.won > story.map.lost);
        assert!(games.iter().all(|m| m.acs <= story.best.acs));
        let run = story.run.unwrap();
        assert!(run.iter().all(|m| m.result == MatchResult::Victory));
        assert!(run.windows(2).all(|w| w[0].played_at <= w[1].played_at));
        let climb = story.climb.unwrap();
        assert_eq!(climb.to, history.last().unwrap().rank);
        assert!(climb.points.iter().all(|p| p.1 <= ladder(&climb.high).unwrap()));
    }

    #[test]
    fn a_few_matches_are_not_a_story_and_losses_are_not_a_best_map() {
        let games = Api::new(Demo::default()).matches(0, 200).unwrap().matches;
        assert_eq!(Story::of(&games[..LEAST - 1], 4, &[]), None);
        let lost: Vec<_> = games.into_iter().map(|m| Match { result: MatchResult::Defeat, ..m }).collect();
        let story = Story::of(&lost, lost.len() + 1, &[]).unwrap();
        assert!(!story.best_map && story.partial && story.run.is_none() && story.climb.is_none());
    }
}
