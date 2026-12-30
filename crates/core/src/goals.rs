//! Goals a player sets for themselves, and streaks counted from their matches.

use serde::{Deserialize, Serialize};

use crate::model::{Match, MatchResult, RankRef};
use crate::rank;

/// Averages are taken over this many of the latest competitive matches: enough
/// to be steady, few enough that practice shows.
pub const WINDOW: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Measured in ladder points, see [`rank::ladder`].
    #[default]
    Rank,
    WinRate,
    Kd,
    CombatScore,
    Headshots,
}

impl Kind {
    pub const ALL: [Self; 5] = [Self::Rank, Self::WinRate, Self::Kd, Self::CombatScore, Self::Headshots];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rank => "Rank",
            Self::WinRate => "Win rate",
            Self::Kd => "K/D",
            Self::CombatScore => "Combat score",
            Self::Headshots => "Headshots",
        }
    }

    /// Where the player stands now. `matches` are newest first. `None` until
    /// there is a competitive match to measure.
    pub fn measure(self, current: &RankRef, matches: &[Match]) -> Option<f64> {
        let games: Vec<_> = matches.iter().filter(|m| m.competitive()).take(WINDOW).collect();
        if games.is_empty() {
            return None;
        }
        let average = |value: fn(&Match) -> f64| games.iter().map(|m| value(m)).sum::<f64>() / games.len() as f64;
        match self {
            Self::Rank => rank::ladder(current),
            Self::WinRate => Some(average(|m| if m.result == MatchResult::Victory { 100.0 } else { 0.0 })),
            Self::Kd => {
                let total = |value: fn(&Match) -> u32| f64::from(games.iter().map(|m| value(m)).sum::<u32>());
                Some(total(|m| m.kills) / total(|m| m.deaths).max(1.0))
            }
            Self::CombatScore => Some(average(|m| m.acs)),
            Self::Headshots => Some(average(|m| m.headshot_percent)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    pub kind: Kind,
    pub target: f64,
    /// The measure when the goal was set, so progress starts from zero.
    pub start: f64,
    /// Unix milliseconds.
    pub set_at: i64,
}

impl Goal {
    pub fn reached(&self, now: f64) -> bool {
        now >= self.target
    }

    /// Distance covered since the goal was set, from 0 to 1.
    pub fn progress(&self, now: f64) -> f64 {
        if self.reached(now) {
            return 1.0;
        }
        ((now - self.start) / (self.target - self.start).max(f64::EPSILON)).clamp(0.0, 1.0)
    }
}

/// How this computer's goals stand to the ones on the account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sync {
    /// They have never been on this account.
    #[default]
    New,
    /// Changed here since the account last had them.
    Changed,
    Saved,
}

/// The goals to keep, given those here and those on the account. When they
/// differ from the account's, the account needs them.
pub fn agree(here: &[Goal], sync: Sync, account: Vec<Goal>) -> Vec<Goal> {
    match sync {
        Sync::Saved => account,
        Sync::Changed => here.to_vec(),
        Sync::New => {
            let mut goals = account;
            for goal in here {
                if goals.iter().all(|g| g.kind != goal.kind) {
                    goals.push(goal.clone());
                }
            }
            goals
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultStreak {
    /// What the latest competitive matches have in common, and how many.
    pub current: Option<(MatchResult, u32)>,
    pub best_wins: u32,
}

/// Runs of the same result. `matches` are newest first.
pub fn result_streak(matches: &[Match]) -> ResultStreak {
    let results = || matches.iter().filter(|m| m.competitive()).map(|m| m.result);
    let current = results().next().map(|first| (first, results().take_while(|r| *r == first).count() as u32));
    let (mut best_wins, mut run) = (0, 0);
    for result in results() {
        run = if result == MatchResult::Victory { run + 1 } else { 0 };
        best_wins = best_wins.max(run);
    }
    ResultStreak { current, best_wins }
}

/// Days played in a row, now and at best. `days` are day numbers in any order;
/// a streak is still alive if the latest day was yesterday.
pub fn day_streak(days: &[i64], today: i64) -> (u32, u32) {
    let mut days = days.to_vec();
    days.sort_unstable();
    days.dedup();
    let (mut best, mut run, mut last) = (0, 0, None);
    for day in days {
        run = if last == Some(day - 1) { run + 1 } else { 1 };
        best = best.max(run);
        last = Some(day);
    }
    (if last.is_some_and(|day| day >= today - 1) { run } else { 0 }, best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Api;
    use crate::demo::Demo;

    #[test]
    fn measures_the_sample_player() {
        let api = Api::new(Demo::default());
        let (rank, games) = (api.dashboard().unwrap().player.current_rank, api.matches(0, 200).unwrap().matches);
        assert_eq!(Kind::Rank.measure(&rank, &games), Some(1674.0));
        assert_eq!(Kind::WinRate.measure(&rank, &games), Some(60.0));
        assert!((Kind::Kd.measure(&rank, &games).unwrap() - 1.14).abs() < 0.01);
        assert_eq!(Kind::Kd.measure(&rank, &[]), None);
        assert_eq!(result_streak(&games).current, Some((MatchResult::Victory, 3)));
        assert_eq!(result_streak(&[]), ResultStreak { current: None, best_wins: 0 });
    }

    #[test]
    fn goals_here_and_on_the_account_agree() {
        let goal = |kind, target| Goal { kind, target, start: 1.0, set_at: 0 };
        let here = [goal(Kind::Kd, 1.5), goal(Kind::Headshots, 30.0)];
        let account = vec![goal(Kind::Kd, 2.0), goal(Kind::WinRate, 60.0)];
        // First time: nothing is lost, and the account's own goal wins.
        let both = agree(&here, Sync::New, account.clone());
        assert_eq!(both, [account[0].clone(), account[1].clone(), here[1].clone()]);
        // A goal removed on the website goes here too, and the other way round.
        assert_eq!(agree(&here, Sync::Saved, vec![]), []);
        assert_eq!(agree(&here[..1], Sync::Changed, account), here[..1]);
    }

    #[test]
    fn progress_runs_from_start_to_target() {
        let goal = Goal { kind: Kind::Headshots, target: 30.0, start: 20.0, set_at: 0 };
        assert_eq!(goal.progress(15.0), 0.0);
        assert_eq!(goal.progress(25.0), 0.5);
        assert!(goal.reached(30.0) && goal.progress(31.0) == 1.0);
    }

    #[test]
    fn day_streaks_survive_until_a_day_is_missed() {
        assert_eq!(day_streak(&[], 10), (0, 0));
        assert_eq!(day_streak(&[10, 9, 9, 8, 3, 2], 10), (3, 3));
        assert_eq!(day_streak(&[9, 8], 10), (2, 2));
        assert_eq!(day_streak(&[8, 7, 6], 10), (0, 3));
    }
}
