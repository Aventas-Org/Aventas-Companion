//! What happened in one sitting, shown after the game closes.

use serde::{Deserialize, Serialize};

use crate::model::{Match, MatchResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recap {
    /// Newest first.
    pub results: Vec<MatchResult>,
    /// Sum over competitive matches, or `None` if there were none.
    pub rr: Option<i32>,
    pub kd: f64,
    pub acs: f64,
    /// From the latest match.
    pub map: String,
    pub agent: String,
}

impl Recap {
    /// Sums up the matches played at or after `since`. `None` if there are none.
    pub fn since(matches: &[Match], since: i64) -> Option<Self> {
        let games: Vec<_> = matches.iter().filter(|m| m.played_at >= since).collect();
        let latest = games.iter().max_by_key(|m| m.played_at)?;
        let sum = |value: fn(&Match) -> u32| f64::from(games.iter().map(|m| value(m)).sum::<u32>());
        let rr: Vec<_> = games.iter().filter(|m| m.competitive()).filter_map(|m| m.rr_change).collect();
        Some(Self {
            results: games.iter().map(|m| m.result).collect(),
            rr: (!rr.is_empty()).then(|| rr.iter().sum()),
            kd: sum(|m| m.kills) / sum(|m| m.deaths).max(1.0),
            acs: games.iter().map(|m| m.acs).sum::<f64>() / games.len() as f64,
            map: latest.map.clone(),
            agent: latest.agent.clone(),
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
}
