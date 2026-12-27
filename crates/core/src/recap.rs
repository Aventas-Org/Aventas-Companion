//! What happened in one sitting or one week.

use serde::{Deserialize, Serialize};

use crate::model::{Match, MatchResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Span {
    Session,
    Week,
}

/// The agent that did best, and how often it won.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BestAgent {
    pub name: String,
    pub won: u32,
    pub games: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recap {
    pub span: Span,
    /// Newest first.
    pub results: Vec<MatchResult>,
    /// Sum over competitive matches, or `None` if there were none.
    pub rr: Option<i32>,
    pub kd: f64,
    pub acs: f64,
    /// From the latest match.
    pub map: String,
    pub agent: String,
    /// Among agents played at least twice.
    pub best: Option<BestAgent>,
}

impl Recap {
    /// Sums up the matches played at or after `since`. `None` if there are none.
    pub fn since(matches: &[Match], since: i64) -> Option<Self> {
        Self::of(Span::Session, matches.iter().filter(|m| m.played_at >= since).collect())
    }

    /// Sums up the week from `start` up to, not including, `end`.
    pub fn week(matches: &[Match], start: i64, end: i64) -> Option<Self> {
        Self::of(Span::Week, matches.iter().filter(|m| (start..end).contains(&m.played_at)).collect())
    }

    fn of(span: Span, games: Vec<&Match>) -> Option<Self> {
        let latest = games.iter().max_by_key(|m| m.played_at)?;
        let sum = |value: fn(&Match) -> u32| f64::from(games.iter().map(|m| value(m)).sum::<u32>());
        let rr: Vec<_> = games.iter().filter(|m| m.competitive()).filter_map(|m| m.rr_change).collect();
        Some(Self {
            span,
            results: games.iter().map(|m| m.result).collect(),
            rr: (!rr.is_empty()).then(|| rr.iter().sum()),
            kd: sum(|m| m.kills) / sum(|m| m.deaths).max(1.0),
            acs: games.iter().map(|m| m.acs).sum::<f64>() / games.len() as f64,
            map: latest.map.clone(),
            agent: latest.agent.clone(),
            best: best_agent(&games),
        })
    }

    /// The sample player's last three matches.
    pub fn example() -> Self {
        let games = crate::api::Api::new(crate::demo::Demo::default()).matches(0, 200).map(|page| page.matches);
        games
            .ok()
            .and_then(|games| Self::since(&games, games.get(2)?.played_at))
            .expect("bundled sample data has three matches")
    }

    pub fn count(&self, result: MatchResult) -> usize {
        self.results.iter().filter(|r| **r == result).count()
    }
}

fn best_agent(games: &[&Match]) -> Option<BestAgent> {
    let mut agents: Vec<BestAgent> = Vec::new();
    for game in games {
        let won = u32::from(game.result == MatchResult::Victory);
        match agents.iter_mut().find(|a| a.name == game.agent) {
            Some(agent) => {
                agent.won += won;
                agent.games += 1;
            }
            None => agents.push(BestAgent { name: game.agent.clone(), won, games: 1 }),
        }
    }
    // As if each agent had one more win and one more loss, so that a few lucky
    // games don't beat a long good run.
    let rate = |a: &BestAgent| f64::from(a.won + 1) / f64::from(a.games + 2);
    agents
        .into_iter()
        .filter(|a| a.games >= 2 && a.won > 0)
        .max_by(|a, b| rate(a).total_cmp(&rate(b)).then(a.games.cmp(&b.games)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_only_the_session() {
        let recap = Recap::example();
        assert_eq!(recap.results.len(), 3);
        assert_eq!(recap.map, "Bind");
        // Two competitive wins; the unrated match in between moves no RR.
        assert_eq!(recap.rr, Some(17 + 15));
        let json = serde_json::to_string(&recap).unwrap();
        assert_eq!(serde_json::from_str::<Recap>(&json).unwrap().results, recap.results);
        assert_eq!(Recap::since(&[], 0), None);
    }

    #[test]
    fn a_week_ends_before_the_next_begins() {
        let games = crate::api::Api::new(crate::demo::Demo::default()).matches(0, 200).unwrap().matches;
        let (newest, oldest) = (games[0].played_at, games[9].played_at);
        let week = Recap::week(&games, oldest, newest).unwrap();
        assert_eq!((week.span, week.results.len()), (Span::Week, 9));
        let best = week.best.unwrap();
        assert!(best.games >= 2 && best.won <= best.games);
        assert_eq!(Recap::week(&games, newest + 1, newest + 2), None);
    }
}
