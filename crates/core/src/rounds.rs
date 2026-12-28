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
}

/// Players are positions in [`Lobby::players`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kill {
    /// Milliseconds into the round.
    pub at: u32,
    pub killer: usize,
    pub victim: usize,
    pub weapon: String,
    #[serde(default)]
    pub assists: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Elimination,
    SpikeDetonated,
    SpikeDefused,
    TimeExpired,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

/// One round from the member's side.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mine {
    pub kills: u32,
    pub died: bool,
    pub assists: u32,
    pub first_kill: bool,
    pub first_death: bool,
    /// A teammate killed whoever killed the member soon after.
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
    }

    fn me(&self) -> usize {
        self.players.iter().position(|p| p.you).unwrap_or_default()
    }

    fn side(&self, player: usize) -> Option<Side> {
        self.players.get(player).map(|p| p.side)
    }

    pub fn mine(&self, round: &Round) -> Mine {
        let me = self.me();
        let mut mine = Mine::default();
        let count = |side| self.players.iter().filter(|p| p.side == side).count();
        let (mut allies, mut enemies) = (count(Side::Ally), count(Side::Enemy));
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
                        && self.side(later.killer) == Some(Side::Ally)
                        && later.at.saturating_sub(kill.at) <= TRADE
                });
            }
            match self.side(kill.victim) {
                // Brought back and killed again still leaves one fewer standing.
                Some(_) if dead.contains(&kill.victim) => {}
                Some(Side::Ally) => allies = allies.saturating_sub(1),
                Some(Side::Enemy) => enemies = enemies.saturating_sub(1),
                None => {}
            }
            dead.push(kill.victim);
            if allies == 1 && enemies > 0 && !dead.contains(&me) && mine.clutch.is_none() {
                mine.clutch = Some(Clutch { enemies, won: round.won });
            }
        }
        mine
    }

    /// The share of rounds the member was useful in, 0 to 100.
    pub fn kast(&self) -> f64 {
        let useful = self.rounds.iter().filter(|round| self.mine(round).useful()).count();
        useful as f64 * 100.0 / self.rounds.len().max(1) as f64
    }

    pub fn first_kills(&self, player: usize) -> usize {
        self.rounds.iter().filter(|r| r.kills.first().is_some_and(|k| k.killer == player && k.victim != player)).count()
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
        }
    }

    /// The member is 0, a teammate 1, and the other team 2 and 3.
    fn lobby(kills: &[(u32, usize, usize)], won: bool) -> Lobby {
        let kills = kills
            .iter()
            .map(|&(at, killer, victim)| Kill { at, killer, victim, weapon: "Vandal".into(), assists: vec![] })
            .collect();
        let round = Round { won, outcome: Outcome::Elimination, attacking: true, kills, spent: None };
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
    fn broken_references_are_noticed() {
        assert!(lobby(&[(1, 0, 2)], true).sound());
        assert!(!lobby(&[(1, 0, 9)], true).sound());
    }
}
