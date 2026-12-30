//! Sample data for looking around without an account. The bundle is captured
//! from the website's own API handlers and seed player by
//! `scripts/capture-api-fixtures.ts`, so it doubles as the contract fixture.

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::api::{ApiError, Reply, Transport};
use crate::combat::{Combat, Duel};
use crate::model::{Averages, Match, MatchResult, Period, ScoreLine, SharedMatch, Teammate, Teammates};
use crate::rounds::Side;

fn bundle() -> &'static BTreeMap<String, Value> {
    static BUNDLE: OnceLock<BTreeMap<String, Value>> = OnceLock::new();
    BUNDLE.get_or_init(|| {
        serde_json::from_str(include_str!("../fixtures/companion-api.json")).expect("bundled sample data is valid JSON")
    })
}

/// Moves every timestamp by `offset` so the sample always looks current.
fn shift(value: &mut Value, offset: i64) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(|v| shift(v, offset)),
        Value::Object(map) => {
            for (key, item) in map {
                match (key.as_str(), item.as_i64()) {
                    ("playedAt" | "at" | "lastUpdated" | "accountCreatedAt" | "until", Some(time)) => {
                        *item = (time + offset).into()
                    }
                    _ => shift(item, offset),
                }
            }
        }
        _ => {}
    }
}

/// The sample player's kills and deaths, played out once for each period.
fn combat(period: &str) -> &'static Combat {
    static ALL: OnceLock<BTreeMap<&str, Combat>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let games = serde_json::from_value::<Vec<Match>>(bundle()["matches"]["matches"].clone()).unwrap_or_default();
        let games: Vec<_> = games.into_iter().filter(Match::competitive).collect();
        let duels: Vec<_> = games.iter().map(|g| Duel::of(g, &crate::demo_rounds::play(g))).collect();
        let first = |many: usize| {
            let many = many.min(games.len());
            Combat { matches: many as u32, known: many as u32, duels: duels[..many].concat() }
        };
        Period::ALL.map(|p| (p.query(), first(p.query().parse().unwrap_or(usize::MAX)))).into()
    });
    all.get(period).unwrap_or(&all["all"])
}

/// Two sample friends, played by allies from the sample matches, so their
/// figures are the ones on each scoreboard.
fn teammates(offset: i64) -> Teammates {
    const FRIENDS: [(&str, &str, usize, [&str; 4]); 2] = [
        ("Kestrel", "WING", 2, ["Sova", "Fade", "Skye", "Omen"]),
        ("Juno", "0110", 3, ["Killjoy", "Sage", "Cypher", "Viper"]),
    ];
    let games = serde_json::from_value::<Vec<Match>>(bundle()["matches"]["matches"].clone()).unwrap_or_default();
    let games: Vec<_> = games.into_iter().filter(Match::competitive).collect();
    let average = |lines: &[(MatchResult, ScoreLine, f64)]| {
        let count = |wanted| lines.iter().filter(|(result, ..)| *result == wanted).count() as u32;
        let over = lines.len().max(1) as f64;
        let deaths = lines.iter().map(|(_, l, _)| l.deaths).sum::<u32>().max(1);
        Averages {
            games: lines.len() as u32,
            wins: count(MatchResult::Victory),
            losses: count(MatchResult::Defeat),
            kd: f64::from(lines.iter().map(|(_, l, _)| l.kills).sum::<u32>()) / f64::from(deaths),
            acs: lines.iter().map(|(_, l, _)| l.acs).sum::<f64>() / over,
            adr: lines.iter().map(|(.., adr)| adr).sum::<f64>() / over,
        }
    };
    let own = |game: &Match| {
        let Match { agent, kills, deaths, assists, .. } = game.clone();
        (game.result, ScoreLine { agent, kills, deaths, assists, acs: game.acs }, game.adr)
    };
    let friend = |(index, (name, tagline, every, picks)): (usize, (&str, &str, usize, [&str; 4]))| {
        let (mut you, mut them, mut without, mut matches) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (at, game) in games.iter().enumerate() {
            let lobby = crate::demo_rounds::play(game);
            let beside = lobby
                .players
                .iter()
                .filter(|p| p.side == Side::Ally && !p.you)
                .min_by_key(|p| picks.iter().position(|a| *a == p.agent).unwrap_or(picks.len()));
            let Some(ally) = beside.filter(|_| at % every == index) else {
                without.push(own(game));
                continue;
            };
            let line = ScoreLine {
                agent: ally.agent.clone(),
                kills: ally.kills,
                deaths: ally.deaths,
                assists: ally.assists,
                acs: ally.acs,
            };
            you.push(own(game));
            them.push((game.result, line.clone(), ally.adr));
            matches.push(SharedMatch {
                id: game.id.clone(),
                map: game.map.clone(),
                result: game.result,
                rounds_won: game.rounds_won,
                rounds_lost: game.rounds_lost,
                played_at: game.played_at + offset,
                you: own(game).1,
                them: line,
            });
        }
        Teammate {
            id: format!("sample-{index}"),
            name: name.into(),
            tagline: Some(tagline.into()),
            since: matches.last().map_or(0, |m| m.played_at),
            you: average(&you),
            them: average(&them),
            without: average(&without),
            matches,
        }
    };
    Teammates { teammates: FRIENDS.into_iter().enumerate().map(friend).collect(), invite_expires_at: None }
}

/// Serves the sample player. Never touches the network.
pub struct Demo {
    offset: i64,
}

impl Default for Demo {
    fn default() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        Self::at(now)
    }
}

impl Demo {
    /// Sample data as it looks at `now` (Unix milliseconds).
    pub fn at(now: i64) -> Self {
        let captured = bundle()["profile"]["player"]["lastUpdated"].as_i64().unwrap_or(now);
        Self { offset: now - captured }
    }
}

impl Transport for Demo {
    fn send(&self, path: &str, body: Option<&Value>) -> Result<Reply, ApiError> {
        if body.is_some() {
            return Err(ApiError::Rejected("Sign in to change this. You're viewing sample data.".into()));
        }
        let path = path.strip_prefix("/api/companion/").unwrap_or(path);
        if let Some(period) = path.strip_prefix("combat?period=") {
            return Ok(Reply { status: 200, body: serde_json::to_string(combat(period)).unwrap_or_default() });
        }
        if path == "teammates" {
            let body = serde_json::to_string(&teammates(self.offset)).unwrap_or_default();
            return Ok(Reply { status: 200, body });
        }
        let (key, term) = match path.split_once('?') {
            Some(("matches", _)) => ("matches", None),
            Some(("players", query)) => ("players", Some(query.trim_start_matches("q=").to_lowercase())),
            _ => (path, None),
        };
        let Some(mut value) = bundle().get(key).cloned() else {
            return Ok(Reply { status: 404, body: "{}".into() });
        };
        if let Some(players) = term.and_then(|t| Some((t, value.get_mut("players")?.as_array_mut()?))) {
            let (term, players) = players;
            let name = term.split("%23").next().unwrap_or_default();
            players.retain(|p| p["riotId"].as_str().is_some_and(|id| id.to_lowercase().starts_with(name)));
        }
        shift(&mut value, self.offset);
        if let Some(game) = value.get("match").and_then(|game| serde_json::from_value(game.clone()).ok()) {
            value["lobby"] = serde_json::to_value(crate::demo_rounds::play(&game)).unwrap_or_default();
        }
        Ok(Reply { status: 200, body: value.to_string() })
    }
}

/// A brand-new member with no matches, for tests.
pub struct EmptyMember;

impl Transport for EmptyMember {
    fn send(&self, path: &str, body: Option<&Value>) -> Result<Reply, ApiError> {
        let name = path.trim_start_matches("/api/companion/").split(['?', '/']).next().unwrap_or_default();
        match bundle().get(&format!("empty:{name}")) {
            Some(value) if body.is_none() => Ok(Reply { status: 200, body: value.to_string() }),
            _ => Ok(Reply { status: 404, body: "{}".into() }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Api;

    /// The contract test: every endpoint decodes real handler output.
    #[test]
    fn decodes_every_endpoint() {
        let now = 2_000_000_000_000;
        let api = Api::new(Demo::at(now));
        assert!(api.profile().unwrap().meta.is_demo);
        let dashboard = api.dashboard().unwrap();
        assert_eq!(dashboard.player.last_updated, now);
        assert_eq!(dashboard.statistics.games, 36);
        let page = api.matches(0, 200).unwrap();
        assert_eq!(page.total, page.matches.len());
        for game in &page.matches {
            assert!(game.played_at < now);
            assert_eq!(api.match_detail(&game.id).unwrap().game.id, game.id);
        }
        for period in Period::ALL {
            assert!(!api.agents(period).unwrap().agents.is_empty());
            assert!(!api.maps(period).unwrap().maps.is_empty());
            assert!(!api.progress(period).unwrap().series.is_empty());
            assert!(!api.analytics(period).unwrap().records.is_empty());
        }
        assert!(!api.insights().unwrap().insights.is_empty());
        let pro = api.pro().unwrap();
        assert!(pro.active && pro.until.is_some_and(|until| until > now));
        assert_eq!(pro.prefs.badge_name(), Some("Heater"));
        let found = api.search_players("Nova#AVNT").unwrap().players;
        assert!(api.player(&found[0].handle).unwrap().player.statistics.is_some());
        assert_eq!(api.search_players("ember").unwrap().players[0].riot_id, "Ember");
        assert!(api.search_players("zzz").unwrap().players.is_empty());
        assert!(!api.riot().unwrap().available);
        for mate in api.teammates().unwrap().teammates {
            assert_eq!((mate.you.games, mate.you.games + mate.without.games), (mate.matches.len() as u32, 36));
            assert_eq!(mate.you.wins, mate.them.wins);
            for shared in &mate.matches {
                let detail = api.match_detail(&shared.id).unwrap();
                assert_eq!((&detail.game.agent, detail.game.kills), (&shared.you.agent, shared.you.kills));
                assert!(
                    detail
                        .lobby
                        .unwrap()
                        .players
                        .iter()
                        .any(|p| p.agent == shared.them.agent && p.kills == shared.them.kills)
                );
            }
        }
        assert!(matches!(api.set_public(true), Err(ApiError::Rejected(_))));
    }

    #[test]
    fn decodes_a_member_without_matches() {
        let api = Api::new(EmptyMember);
        assert_eq!(api.dashboard().unwrap().statistics.games, 0);
        assert!(!api.profile().unwrap().meta.has_riot_link);
        assert!(api.matches(0, 10).unwrap().matches.is_empty());
        assert!(api.agents(Period::All).unwrap().agents.is_empty());
        assert!(api.maps(Period::All).unwrap().maps.is_empty());
        assert!(api.progress(Period::All).unwrap().rank_history.is_empty());
        assert!(api.analytics(Period::All).unwrap().records.is_empty());
        assert!(api.insights().unwrap().insights.is_empty());
        assert_eq!(api.pro().unwrap(), Default::default());
        assert!(api.player("x").is_ok_and(|p| p.player.statistics.is_none()) || api.player("x").is_err());
    }
}
