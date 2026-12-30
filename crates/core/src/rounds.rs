//! What happened inside a match: who was in it, and every round kill by kill.
//!
//! Riot lets apps show a player's stats only once that player agreed to share
//! them, so everyone but the member is known by agent unless `name` is set.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Ally,
    Enemy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyPlayer {
    /// Only for someone who shares their stats with Aventas.
    #[serde(default)]
    pub name: Option<String>,
    pub agent: String,
    pub side: Side,
    #[serde(default)]
    pub you: bool,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub acs: f64,
    pub adr: f64,
    pub headshot_percent: f64,
    /// How often each ability was used, where known.
    #[serde(default)]
    pub casts: Option<Casts>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Casts {
    pub grenade: u32,
    pub ability1: u32,
    pub ability2: u32,
    pub ultimate: u32,
}

/// A point on the map in the game's own units, which are centimetres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Where someone stood at a kill, a plant or a defuse.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stand {
    pub player: usize,
    pub x: f64,
    pub y: f64,
    /// Which way they looked, in radians.
    pub facing: f64,
}

/// Players are positions in [`Lobby::players`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Kill {
    /// Milliseconds into the round.
    pub at: u32,
    pub killer: usize,
    pub victim: usize,
    /// A weapon, or the ability that did it.
    pub weapon: String,
    #[serde(default)]
    pub assists: Vec<usize>,
    /// Everyone still alive just after it.
    #[serde(default)]
    pub stands: Vec<Stand>,
    /// Where the victim fell.
    #[serde(default)]
    pub fell: Option<Point>,
}

/// The spike being planted or defused.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spike {
    pub at: u32,
    pub player: usize,
    #[serde(default)]
    pub place: Option<Point>,
    #[serde(default)]
    pub stands: Vec<Stand>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Elimination,
    SpikeDetonated,
    SpikeDefused,
    TimeExpired,
    #[default]
    #[serde(other)]
    Unknown,
}

impl Outcome {
    pub fn words(self) -> &'static str {
        match self {
            Self::Elimination => "elimination",
            Self::SpikeDetonated => "spike detonation",
            Self::SpikeDefused => "spike defuse",
            Self::TimeExpired => "time running out",
            Self::Unknown => "other means",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub won: bool,
    pub outcome: Outcome,
    pub attacking: bool,
    /// In the order they happened.
    pub kills: Vec<Kill>,
    /// Credits the member spent.
    #[serde(default)]
    pub spent: Option<u32>,
    #[serde(default)]
    pub plant: Option<Spike>,
    #[serde(default)]
    pub defuse: Option<Spike>,
    /// What each player's weapon and shield were worth, by position in
    /// [`Lobby::players`], or empty.
    #[serde(default)]
    pub loadouts: Vec<u32>,
}

/// Where the member's shots landed.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Hits {
    pub head: u32,
    pub body: u32,
    pub leg: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lobby {
    pub players: Vec<LobbyPlayer>,
    pub rounds: Vec<Round>,
    #[serde(default)]
    pub hits: Option<Hits>,
}

/// The member alone against `enemies`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clutch {
    pub enemies: usize,
    pub won: bool,
}

/// One round from one player's side, usually the member's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mine {
    pub kills: u32,
    pub died: bool,
    pub assists: u32,
    pub first_kill: bool,
    pub first_death: bool,
    /// A teammate killed whoever killed them soon after.
    pub traded: bool,
    pub clutch: Option<Clutch>,
}

impl Mine {
    /// Riot's community measure of a useful round: a kill, an assist, living,
    /// or being traded.
    pub fn useful(&self) -> bool {
        self.kills > 0 || self.assists > 0 || !self.died || self.traded
    }
}

/// How soon a death must be answered to count as traded, in milliseconds.
const TRADE: u32 = 5_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HalfStats {
    pub played: u32,
    pub won: u32,
    pub kills: u32,
    pub deaths: u32,
}

/// What one player did across the match, beyond the usual figures.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tally {
    /// The share of rounds they were useful in, 0 to 100.
    pub kast: f64,
    pub first_kills: u32,
    pub first_deaths: u32,
    /// Rounds with three kills or more.
    pub big_rounds: u32,
    pub clutches: u32,
    pub traded: u32,
}

impl Lobby {
    /// Only a match whose every reference holds together can be shown.
    pub fn sound(&self) -> bool {
        let known = |player: &usize| *player < self.players.len();
        self.players.iter().filter(|p| p.you && p.side == Side::Ally).count() == 1
            && !self.rounds.is_empty()
            && self
                .rounds
                .iter()
                .flat_map(|r| &r.kills)
                .all(|k| known(&k.killer) && known(&k.victim) && k.assists.iter().all(known))
            && self.rounds.iter().all(|r| {
                let spikes = || r.plant.iter().chain(&r.defuse);
                let mut stands = r.kills.iter().flat_map(|k| &k.stands).chain(spikes().flat_map(|s| &s.stands));
                stands.all(|s| known(&s.player) && s.x.is_finite() && s.y.is_finite() && s.facing.is_finite())
                    && spikes().all(|s| known(&s.player))
                    && r.kills.is_sorted_by_key(|k| k.at)
            })
    }

    pub fn me(&self) -> usize {
        self.players.iter().position(|p| p.you).unwrap_or_default()
    }

    pub fn side(&self, player: usize) -> Option<Side> {
        self.players.get(player).map(|p| p.side)
    }

    pub fn mine(&self, round: &Round) -> Mine {
        self.part(round, self.me())
    }

    /// One player's part in a round.
    pub fn part(&self, round: &Round, me: usize) -> Mine {
        let ours = self.side(me).unwrap_or(Side::Ally);
        let mut mine = Mine::default();
        let count = |side| self.players.iter().filter(|p| p.side == side).count();
        let mut allies = count(ours);
        let mut enemies = self.players.len() - allies;
        let mut dead = Vec::new();
        for (index, kill) in round.kills.iter().enumerate() {
            mine.kills += u32::from(kill.killer == me && kill.victim != me);
            mine.assists += u32::from(kill.assists.contains(&me));
            if index == 0 {
                mine.first_kill = kill.killer == me && kill.victim != me;
                mine.first_death = kill.victim == me;
            }
            if kill.victim == me {
                mine.died = true;
                mine.traded = round.kills[index + 1..].iter().any(|later| {
                    later.victim == kill.killer
                        && self.side(later.killer) == Some(ours)
                        && later.at.saturating_sub(kill.at) <= TRADE
                });
            }
            match self.side(kill.victim) {
                // Brought back and killed again still leaves one fewer standing.
                Some(_) if dead.contains(&kill.victim) => {}
                Some(side) if side == ours => allies = allies.saturating_sub(1),
                Some(_) => enemies = enemies.saturating_sub(1),
                None => {}
            }
            dead.push(kill.victim);
            if allies == 1 && enemies > 0 && !dead.contains(&me) && mine.clutch.is_none() {
                mine.clutch = Some(Clutch { enemies, won: round.won == (ours == Side::Ally) });
            }
        }
        mine
    }

    /// The share of rounds the member was useful in, 0 to 100.
    pub fn kast(&self) -> f64 {
        self.tally(self.me()).kast
    }

    pub fn tally(&self, player: usize) -> Tally {
        let mut tally = Tally::default();
        let mut useful = 0;
        for part in self.rounds.iter().map(|round| self.part(round, player)) {
            useful += u32::from(part.useful());
            tally.first_kills += u32::from(part.first_kill);
            tally.first_deaths += u32::from(part.first_death);
            tally.big_rounds += u32::from(part.kills >= 3);
            tally.clutches += u32::from(part.clutch.is_some_and(|c| c.won));
            tally.traded += u32::from(part.traded);
        }
        tally.kast = f64::from(useful) * 100.0 / self.rounds.len().max(1) as f64;
        tally
    }

    /// The member's round most worth seeing again, if any stands out: the most
    /// kills, counting everyone faced alone in a clutch they won.
    pub fn best_round(&self) -> Option<usize> {
        let worth = |round: &Round| {
            let mine = self.mine(round);
            let clutch = mine.clutch.filter(|c| c.won).map_or(0, |c| c.enemies as u32);
            (mine.kills + clutch, round.won)
        };
        let rounds = self.rounds.iter().map(worth).enumerate().filter(|(_, (worth, _))| *worth >= 2);
        // The first of equals.
        rounds.rev().max_by_key(|(_, worth)| *worth).map(|(index, _)| index)
    }

    /// The member's kills by weapon, most first.
    pub fn weapons(&self) -> Vec<(&str, u32)> {
        let me = self.me();
        let mut weapons: Vec<(&str, u32)> = Vec::new();
        for kill in self.rounds.iter().flat_map(|r| &r.kills).filter(|k| k.killer == me && k.victim != me) {
            match weapons.iter_mut().find(|(name, _)| *name == kill.weapon) {
                Some((_, count)) => *count += 1,
                None => weapons.push((&kill.weapon, 1)),
            }
        }
        weapons.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        weapons
    }

    /// The other team, with how often the member killed each and was killed.
    pub fn duels(&self) -> Vec<(&LobbyPlayer, u32, u32)> {
        let me = self.me();
        let count = |killer, victim| {
            let all = self.rounds.iter().flat_map(|r| &r.kills);
            all.filter(|k| k.killer == killer && k.victim == victim).count() as u32
        };
        let enemies = self.players.iter().enumerate().filter(|(_, p)| p.side == Side::Enemy);
        enemies.map(|(at, player)| (player, count(me, at), count(at, me))).collect()
    }

    pub fn half(&self, attacking: bool) -> HalfStats {
        let mut half = HalfStats::default();
        for round in self.rounds.iter().filter(|r| r.attacking == attacking) {
            let mine = self.mine(round);
            half.played += 1;
            half.won += u32::from(round.won);
            half.kills += mine.kills;
            half.deaths += u32::from(mine.died);
        }
        half
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(side: Side, you: bool) -> LobbyPlayer {
        let agent = "Jett".into();
        LobbyPlayer {
            name: None,
            agent,
            side,
            you,
            kills: 0,
            deaths: 0,
            assists: 0,
            acs: 0.0,
            adr: 0.0,
            headshot_percent: 0.0,
            casts: None,
        }
    }

    /// The member is 0, a teammate 1, and the other team 2 and 3.
    fn lobby(kills: &[(u32, usize, usize)], won: bool) -> Lobby {
        let kills = kills
            .iter()
            .map(|&(at, killer, victim)| Kill { at, killer, victim, weapon: "Vandal".into(), ..Kill::default() })
            .collect();
        let round = Round { won, outcome: Outcome::Elimination, attacking: true, kills, ..Round::default() };
        let players = vec![
            player(Side::Ally, true),
            player(Side::Ally, false),
            player(Side::Enemy, false),
            player(Side::Enemy, false),
        ];
        Lobby { players, rounds: vec![round], hits: None }
    }

    #[test]
    fn a_clutch_is_counted_from_the_last_teammates_death() {
        let game = lobby(&[(1, 2, 1), (2, 0, 2), (3, 0, 3)], true);
        let mine = game.mine(&game.rounds[0]);
        assert_eq!(mine.clutch, Some(Clutch { enemies: 2, won: true }));
        assert_eq!((mine.kills, mine.died, mine.first_kill), (2, false, false));
        assert_eq!(game.weapons(), [("Vandal", 2)]);
        assert_eq!(game.duels().iter().map(|d| (d.1, d.2)).collect::<Vec<_>>(), [(1, 0), (1, 0)]);
    }

    #[test]
    fn only_a_quick_answer_is_a_trade() {
        let quick = lobby(&[(1_000, 2, 0), (4_000, 1, 2)], true);
        assert!(quick.mine(&quick.rounds[0]).traded && quick.kast() == 100.0);
        let slow = lobby(&[(1_000, 2, 0), (9_000, 1, 2)], true);
        let mine = slow.mine(&slow.rounds[0]);
        assert!(mine.first_death && !mine.traded && mine.clutch.is_none() && slow.kast() == 0.0);
    }

    #[test]
    fn everyone_is_tallied_from_their_own_side() {
        // 3 is left alone against both of the member's team and wins.
        let game = lobby(&[(1, 0, 2), (2, 3, 0), (3, 3, 1)], false);
        let last = game.tally(3);
        assert_eq!((last.clutches, last.first_kills, last.kast), (1, 0, 100.0));
        assert!(game.tally(2).traded == 1 && game.tally(2).first_deaths == 1);
        assert_eq!(game.tally(0).first_kills, 1);
    }

    #[test]
    fn the_best_round_has_the_most_kills_or_a_clutch() {
        assert_eq!(lobby(&[(1, 0, 2)], true).best_round(), None);
        let mut game = lobby(&[(1, 0, 2), (2, 0, 3)], true);
        assert_eq!(game.best_round(), Some(0));
        game.rounds.push(lobby(&[(1, 2, 1), (2, 0, 2), (3, 0, 3)], true).rounds.remove(0));
        assert_eq!(game.best_round(), Some(1));
    }

    #[test]
    fn broken_references_are_noticed() {
        assert!(lobby(&[(1, 0, 2)], true).sound());
        assert!(!lobby(&[(1, 0, 9)], true).sound());
    }

    /// What the website makes of a match in Riot's own format.
    #[test]
    fn reads_what_the_website_makes_of_a_riot_match() {
        #[derive(Deserialize)]
        struct Captured {
            lobby: Lobby,
            duels: Vec<crate::combat::Duel>,
            teammates: crate::model::Teammates,
        }
        let captured: Captured = serde_json::from_str(include_str!("../fixtures/riot.json")).unwrap();
        let lobby = &captured.lobby;
        assert_eq!((lobby.players.len(), lobby.rounds.len()), (4, 3));
        assert!(lobby.players[0].you && lobby.players[0].casts.is_some());
        assert_eq!(lobby.rounds[0].outcome, Outcome::SpikeDetonated);
        assert_eq!(lobby.rounds[0].kills[1].weapon, "Vandal");
        assert!(!lobby.rounds[0].kills[1].stands.is_empty() && lobby.hits.is_some());
        assert_eq!(captured.duels.iter().map(|d| d.won).collect::<Vec<_>>(), [true, true, false]);
        let mate = &captured.teammates.teammates[0];
        assert_eq!((mate.name.as_str(), mate.you.games, mate.without.games), ("Nova1", 1, 1));
        assert_eq!(mate.matches[0].them.agent, "Sova");
    }
}
