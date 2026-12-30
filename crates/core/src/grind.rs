//! Level, weekly missions, badges and mastery, all worked out from the
//! player's own finished matches. The rules are the website's
//! (`src/companion/lib/grind.mjs`), so a player has the same level on both;
//! `tests` hold this to its output.

use crate::goals::day_streak;
use crate::model::{Match, MatchResult};
use crate::review::score;

/// The website counts this many of the latest matches.
pub const MOST_MATCHES: usize = 500;
const WEEK: i64 = 7 * 86_400_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Duelist,
    Initiator,
    Controller,
    Sentinel,
}

impl Role {
    pub const ALL: [Self; 4] = [Self::Duelist, Self::Initiator, Self::Controller, Self::Sentinel];

    pub fn label(self) -> &'static str {
        match self {
            Self::Duelist => "Duelist",
            Self::Initiator => "Initiator",
            Self::Controller => "Controller",
            Self::Sentinel => "Sentinel",
        }
    }
}

/// `None` for an agent newer than this list.
pub fn role(agent: &str) -> Option<Role> {
    let name: String = agent.chars().filter(char::is_ascii_alphabetic).map(|c| c.to_ascii_lowercase()).collect();
    Some(match name.as_str() {
        "jett" | "raze" | "reyna" | "phoenix" | "yoru" | "neon" | "iso" | "waylay" => Role::Duelist,
        "sova" | "breach" | "skye" | "kayo" | "fade" | "gekko" | "tejo" => Role::Initiator,
        "omen" | "brimstone" | "viper" | "astra" | "harbor" | "clove" => Role::Controller,
        "sage" | "cypher" | "killjoy" | "chamber" | "deadlock" | "vyse" | "veto" => Role::Sentinel,
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub level: u32,
    /// XP earned since this level began, and how much the level takes.
    pub into: u32,
    pub needed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mission {
    pub id: &'static str,
    pub title: &'static str,
    pub value: u32,
    pub target: u32,
    pub xp: u32,
}

impl Mission {
    pub fn done(&self) -> bool {
        self.value >= self.target
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Badge {
    pub id: &'static str,
    pub name: &'static str,
    pub detail: &'static str,
    pub value: u32,
    /// 0 while locked, then 1 to 4.
    pub tier: usize,
    /// What the next tier takes. `None` at the top.
    pub next: Option<u32>,
    /// How far along to the next tier, from 0 to 1.
    pub progress: f64,
}

impl Badge {
    pub fn tier_name(&self) -> &'static str {
        ["Locked", "Bronze", "Silver", "Gold", "Apex"][self.tier]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mastery {
    pub agent: String,
    pub role: Option<Role>,
    pub games: u32,
    pub wins: u32,
    pub score: f64,
    pub xp: u32,
    /// 1 to 10.
    pub level: usize,
    pub progress: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RoleRecord {
    pub role: Role,
    pub games: u32,
    pub wins: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grind {
    pub matches: usize,
    pub total_xp: u32,
    pub level: Level,
    pub win_streak: u32,
    pub day_streak: u32,
    pub missions: Vec<Mission>,
    pub badges: Vec<Badge>,
    /// Most XP first.
    pub agents: Vec<Mastery>,
    pub roles: Vec<RoleRecord>,
}

fn won(game: &&Match) -> bool {
    game.result == MatchResult::Victory
}

fn count(games: &[&Match], test: impl Fn(&&Match) -> bool) -> u32 {
    games.iter().filter(|m| test(m)).count() as u32
}

/// How many different things `pick` finds.
fn kinds<T: PartialEq>(games: &[&Match], pick: impl Fn(&Match) -> Option<T>) -> u32 {
    let mut seen = Vec::new();
    for found in games.iter().filter_map(|m| pick(m)) {
        if !seen.contains(&found) {
            seen.push(found);
        }
    }
    seen.len() as u32
}

fn longest_wins(games: &[&Match]) -> u32 {
    let (mut best, mut run) = (0, 0);
    for game in games {
        run = if won(game) { run + 1 } else { 0 };
        best = best.max(run);
    }
    best
}

fn highest(games: &[&Match], value: fn(&Match) -> f64) -> u32 {
    games.iter().map(|m| value(m)).fold(0.0, f64::max).round() as u32
}

type Measure = fn(&[&Match]) -> u32;

/// Each week has four of these, picked by the week itself.
const MISSIONS: [(&str, &str, u32, u32, Measure); 14] = [
    ("win5", "Win five matches", 5, 500, |w| count(w, won)),
    ("play8", "Finish eight matches", 8, 350, |w| w.len() as u32),
    ("score70", "Score 70 or more in three matches", 3, 550, |w| count(w, |m| score(m) >= 70)),
    ("acs250", "Reach 250 combat score twice", 2, 450, |w| count(w, |m| m.acs >= 250.0)),
    ("maps3", "Win on three different maps", 3, 450, |w| kinds(w, |m| won(&m).then(|| m.map.clone()))),
    ("kills100", "Get 100 kills", 100, 400, |w| w.iter().map(|m| m.kills).sum()),
    ("positive4", "Finish four matches with more kills than deaths", 4, 400, |w| count(w, |m| m.kills > m.deaths)),
    ("streak3", "Win three in a row", 3, 600, longest_wins),
    ("roles3", "Win with three different roles", 3, 600, |w| kinds(w, |m| role(&m.agent).filter(|_| won(&m)))),
    ("duelist", "Get 20 kills as a Duelist twice", 2, 450, |w| {
        count(w, |m| role(&m.agent) == Some(Role::Duelist) && m.kills >= 20)
    }),
    ("support", "Win three as a Controller or Sentinel", 3, 500, |w| {
        count(w, |m| won(m) && matches!(role(&m.agent), Some(Role::Controller | Role::Sentinel)))
    }),
    ("assists", "Get 40 assists", 40, 400, |w| w.iter().map(|m| m.assists).sum()),
    ("rr", "Gain 40 RR this week", 40, 650, |w| w.iter().filter_map(|m| m.rr_change).sum::<i32>().max(0) as u32),
    ("hs25", "Land 25% headshots in two matches", 2, 450, |w| count(w, |m| m.headshot_percent >= 25.0)),
];

/// Longest daily streak is measured apart, because it needs a calendar.
const REGULAR: &str = "regular";

const BADGES: [(&str, &str, &str, [u32; 4], Measure); 12] = [
    ("veteran", "Veteran", "matches finished", [10, 50, 150, 400], |a| a.len() as u32),
    ("closer", "Closer", "matches won", [5, 25, 80, 200], |a| count(a, won)),
    ("heater", "Heater", "wins in a row", [3, 5, 8, 12], longest_wins),
    ("standout", "Standout", "matches scored 80+", [1, 5, 20, 50], |a| count(a, |m| score(m) >= 80)),
    ("deadeye", "Deadeye", "% best headshots", [25, 32, 40, 50], |a| highest(a, |m| m.headshot_percent)),
    ("carry", "Carry", "best combat score", [250, 300, 350, 400], |a| highest(a, |m| m.acs)),
    ("cartographer", "Cartographer", "maps won on", [3, 5, 7, 10], |a| kinds(a, |m| won(&m).then(|| m.map.clone()))),
    ("flex", "Flex", "roles won with", [2, 3, 4, 4], |a| kinds(a, |m| role(&m.agent).filter(|_| won(&m)))),
    ("pool", "Agent Pool", "agents won with", [3, 6, 10, 15], |a| kinds(a, |m| won(&m).then(|| m.agent.clone()))),
    ("otp", "One-Trick", "matches on one agent", [10, 40, 100, 250], |a| {
        a.iter().map(|m| count(a, |other| other.agent == m.agent)).max().unwrap_or(0)
    }),
    ("ace", "Ace Hunter", "matches with 30+ kills", [1, 5, 15, 40], |a| count(a, |m| m.kills >= 30)),
    (REGULAR, "Regular", "days in a row", [3, 7, 14, 30], |_| 0),
];

/// XP at which each mastery level begins.
const MASTERY: [u32; 10] = [0, 600, 1500, 2800, 4500, 6600, 9200, 12400, 16200, 20600];

fn level(total: u32) -> Level {
    let (mut level, mut into) = (1, total);
    loop {
        let needed = 400 + level * 60;
        if into < needed {
            return Level { level, into, needed };
        }
        into -= needed;
        level += 1;
    }
}

fn mastery(xp: u32) -> (usize, f64) {
    let level = MASTERY.iter().filter(|from| xp >= **from).count();
    let from = MASTERY[level - 1];
    (level, MASTERY.get(level).map_or(1.0, |next| f64::from(xp - from) / f64::from(next - from)))
}

/// Spreads the missions over the weeks (FNV-1a).
fn shuffle(id: &str, week: i64) -> u32 {
    format!("{id}{week}").bytes().fold(2_166_136_261, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619))
}

/// Adds it all up as of `now`, in a week that began at `week`. `day` numbers
/// the days of the player's own calendar.
pub fn grind(matches: &[Match], now: i64, week: i64, day: impl Fn(i64) -> i64) -> Grind {
    let mut games: Vec<_> = matches.iter().filter(|m| m.played_at <= now).collect();
    games.sort_by_key(|m| std::cmp::Reverse(m.played_at));
    games.truncate(MOST_MATCHES);
    games.reverse();

    let (mut total_xp, mut win_streak) = (0, 0);
    let mut agents: Vec<(Mastery, u32)> = Vec::new();
    for game in &games {
        win_streak = if won(game) { win_streak + 1 } else { 0 };
        let points = score(game);
        let result = match game.result {
            MatchResult::Victory => 60 + (win_streak - 1).min(4) * 15,
            MatchResult::Other => 30,
            MatchResult::Defeat => 0,
        };
        let xp = 100 + result + (f64::from(points) * 1.5).round() as u32;
        total_xp += xp;
        let index = agents.iter().position(|(a, _)| a.agent == game.agent).unwrap_or_else(|| {
            let (agent, role) = (game.agent.clone(), role(&game.agent));
            agents.push((Mastery { agent, role, games: 0, wins: 0, score: 0.0, xp: 0, level: 1, progress: 0.0 }, 0));
            agents.len() - 1
        });
        let (agent, scores) = &mut agents[index];
        agent.games += 1;
        agent.wins += u32::from(won(game));
        agent.xp += xp;
        *scores += points;
    }
    let mut agents: Vec<_> = agents
        .into_iter()
        .map(|(agent, scores)| {
            let (level, progress) = mastery(agent.xp);
            Mastery { score: f64::from(scores) / f64::from(agent.games), level, progress, ..agent }
        })
        .collect();
    agents.sort_by_key(|a| std::cmp::Reverse(a.xp));

    let lately: Vec<_> = games.iter().copied().filter(|m| m.played_at >= week).collect();
    let mut missions = MISSIONS;
    missions.sort_by_key(|mission| shuffle(mission.0, week.div_euclid(WEEK)));
    // Riot's match data has no RR, so nobody is asked for what can't be counted.
    let uncounted = !games.is_empty() && games.iter().all(|m| m.rr_change.is_none());
    let missions: Vec<_> = missions
        .iter()
        .filter(|mission| !(uncounted && mission.0 == "rr"))
        .take(4)
        .map(|&(id, title, target, xp, measure)| Mission { id, title, target, xp, value: measure(&lately).min(target) })
        .collect();
    total_xp += missions.iter().filter(|m| m.done()).map(|m| m.xp).sum::<u32>();

    let days: Vec<_> = games.iter().map(|m| day(m.played_at)).collect();
    let (running, longest) = day_streak(&days, day(now));
    let badges = BADGES
        .iter()
        .map(|&(id, name, detail, tiers, measure)| {
            let value = if id == REGULAR { longest } else { measure(&games) };
            let tier = tiers.iter().filter(|t| value >= **t).count();
            let from = if tier == 0 { 0 } else { tiers[tier - 1] };
            let next = tiers.get(tier).copied();
            let progress = next.map_or(1.0, |next| f64::from(value - from) / f64::from(next - from));
            Badge { id, name, detail, value, tier, next, progress }
        })
        .collect();
    let roles = Role::ALL.map(|kind| RoleRecord {
        role: kind,
        games: count(&games, |m| role(&m.agent) == Some(kind)),
        wins: count(&games, |m| won(m) && role(&m.agent) == Some(kind)),
    });
    Grind {
        matches: games.len(),
        total_xp,
        level: level(total_xp),
        win_streak,
        day_streak: running,
        missions,
        badges,
        agents,
        roles: roles.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Api;
    use crate::demo::Demo;
    use serde_json::Value;

    /// `grind.json` is what the website makes of the sample matches on a
    /// different day for each, written by `scripts/capture-api-fixtures.ts`.
    #[test]
    fn agrees_with_the_website_on_many_days() {
        let expected: Value = serde_json::from_str(include_str!("../fixtures/grind.json")).unwrap();
        let captured = expected["captured"].as_i64().unwrap();
        let days = expected["days"].as_array().unwrap();
        assert!(days.len() > 40);
        let mut seen: Vec<String> = Vec::new();
        for theirs in days {
            let number = |value: &Value| value.as_u64().unwrap() as u32;
            let (now, week) = (theirs["now"].as_i64().unwrap(), theirs["week"].as_i64().unwrap());
            let sample = Demo::at(captured + theirs["moved"].as_i64().unwrap());
            let games = Api::new(sample).matches(0, 500).unwrap().matches;
            let ours = grind(&games, now, week, |ms| ms.div_euclid(86_400_000));
            assert_eq!(ours.matches as u32, number(&theirs["matches"]), "{now}");
            assert_eq!(ours.total_xp, number(&theirs["totalXp"]), "{now}");
            assert_eq!(ours.level.level, number(&theirs["level"]["level"]), "{now}");
            assert_eq!(ours.level.into, number(&theirs["level"]["into"]), "{now}");
            assert_eq!(ours.level.needed, number(&theirs["level"]["needed"]), "{now}");
            assert_eq!(ours.win_streak, number(&theirs["streaks"]["wins"]), "{now}");
            assert_eq!(ours.day_streak, number(&theirs["streaks"]["days"]), "{now}");
            for (mission, their) in ours.missions.iter().zip(theirs["missions"].as_array().unwrap()) {
                assert_eq!(mission.id, their["id"], "{now}");
                assert_eq!(mission.value, number(&their["value"]), "{now} {}", mission.id);
                assert_eq!(mission.target, number(&their["target"]), "{}", mission.id);
                assert_eq!(mission.xp, number(&their["xp"]), "{}", mission.id);
                seen.push(mission.id.into());
            }
            // Moved matches only change the missions.
            let Some(badges) = theirs["badges"].as_array() else { continue };
            assert_eq!(ours.badges.len(), badges.len());
            for (badge, their) in ours.badges.iter().zip(badges) {
                assert_eq!(badge.id, their["id"]);
                assert_eq!(badge.name, their["name"]);
                assert_eq!(badge.value, number(&their["value"]), "{now} {}", badge.id);
                assert_eq!(badge.tier_name(), their["tierName"], "{now} {}", badge.id);
                assert_eq!(badge.next.map(u64::from), their["next"].as_u64(), "{now} {}", badge.id);
                assert!((badge.progress - their["progress"].as_f64().unwrap()).abs() < 1e-9, "{now} {}", badge.id);
            }
            let agents = theirs["agents"].as_array().unwrap();
            assert_eq!(ours.agents.len(), agents.len(), "{now}");
            for (agent, their) in ours.agents.iter().zip(agents) {
                assert_eq!(agent.agent, their["agent"], "{now}");
                assert_eq!(agent.role.map(Role::label), their["role"].as_str(), "{}", agent.agent);
                assert_eq!((agent.games, agent.wins), (number(&their["games"]), number(&their["wins"])), "{now}");
                assert_eq!(agent.xp, number(&their["xp"]), "{now}");
                assert_eq!(agent.level as u32, number(&their["mastery"]["level"]), "{now}");
                assert!((agent.progress - their["mastery"]["progress"].as_f64().unwrap()).abs() < 1e-9, "{now}");
                assert!((agent.score - their["score"].as_f64().unwrap()).abs() < 1e-9, "{now}");
            }
            for (role, their) in ours.roles.iter().zip(theirs["roles"].as_array().unwrap()) {
                assert_eq!(role.role.label(), their["role"]);
                assert_eq!((role.games, role.wins), (number(&their["games"]), number(&their["wins"])), "{now}");
            }
        }
        seen.sort();
        seen.dedup();
        assert!(seen.len() >= 12, "most missions should come up: {seen:?}");
    }

    #[test]
    fn nothing_played_is_level_one() {
        let empty = grind(&[], 0, 0, |ms| ms);
        assert_eq!(empty.level, Level { level: 1, into: 0, needed: 460 });
        assert!(empty.agents.is_empty() && empty.badges.iter().all(|b| b.tier == 0));
    }
}
