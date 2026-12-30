//! Every kill and death the member had, across matches: with what, and where
//! on the map.

use serde::{Deserialize, Serialize};

use crate::model::Match;
use crate::plan::MapPlan;
use crate::rounds::{Lobby, Point};

/// One kill or death of the member's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Duel {
    /// The match it happened in.
    pub game: String,
    pub map: String,
    /// The round, from 0, and milliseconds into it.
    pub round: usize,
    pub at: u32,
    pub attacking: bool,
    /// Whether the member got the kill.
    pub won: bool,
    /// The first kill of the round.
    #[serde(default)]
    pub opening: bool,
    /// A weapon, or the ability that did it.
    pub weapon: String,
    /// The member's agent, and the other player's.
    pub agent: String,
    pub rival: String,
    /// Where the member was, and the other player.
    #[serde(default)]
    pub here: Option<Point>,
    #[serde(default)]
    pub there: Option<Point>,
}

impl Duel {
    pub fn metres(&self) -> Option<f64> {
        let (a, b) = (self.here?, self.there?);
        Some((a.x - b.x).hypot(a.y - b.y) / 100.0)
    }

    /// Everything the member did or suffered in one match, in order.
    pub fn of(game: &Match, lobby: &Lobby) -> Vec<Self> {
        let me = lobby.me();
        let agent = |player: usize| lobby.players[player].agent.clone();
        let mut duels = Vec::new();
        for (index, round) in lobby.rounds.iter().enumerate() {
            for (order, kill) in round.kills.iter().enumerate() {
                // Falling to the spike or your own ability isn't a duel.
                if kill.killer == kill.victim || (kill.killer != me && kill.victim != me) {
                    continue;
                }
                let won = kill.killer == me;
                let killer = kill.stands.iter().find(|s| s.player == kill.killer).map(|s| Point { x: s.x, y: s.y });
                let (here, there) = if won { (killer, kill.fell) } else { (kill.fell, killer) };
                duels.push(Self {
                    game: game.id.clone(),
                    map: game.map.clone(),
                    round: index,
                    at: kill.at,
                    attacking: round.attacking,
                    won,
                    opening: order == 0,
                    weapon: kill.weapon.clone(),
                    agent: agent(me),
                    rival: agent(if won { kill.victim } else { kill.killer }),
                    here,
                    there,
                });
            }
        }
        duels
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Combat {
    /// Ranked matches in the period, and how many of them have their rounds.
    pub matches: u32,
    pub known: u32,
    pub duels: Vec<Duel>,
}

/// How the member did with one weapon, and against it.
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponStats {
    pub name: String,
    pub kills: u32,
    /// Times the member was killed by it.
    pub deaths: u32,
    /// Kills that were the first of their round.
    pub openings: u32,
    /// Matches with at least one kill.
    pub games: u32,
    /// The usual distance of a kill, in metres.
    pub metres: Option<f64>,
    /// The match with the most kills, and how many.
    pub best: Option<(String, u32)>,
}

impl Combat {
    /// Every weapon the member killed with or fell to, most kills first.
    pub fn weapons(&self) -> Vec<WeaponStats> {
        let mut names: Vec<&str> = self.duels.iter().map(|d| d.weapon.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        let mut all: Vec<_> = names
            .into_iter()
            .map(|name| {
                let kills: Vec<_> = self.duels.iter().filter(|d| d.won && d.weapon == name).collect();
                let mut far: Vec<f64> = kills.iter().filter_map(|d| d.metres()).collect();
                far.sort_by(f64::total_cmp);
                let mut games: Vec<(&str, u32)> = Vec::new();
                for kill in &kills {
                    match games.iter_mut().find(|(game, _)| *game == kill.game) {
                        Some((_, count)) => *count += 1,
                        None => games.push((&kill.game, 1)),
                    }
                }
                // Duels come newest match first; the newest of equals wins.
                let best = games.iter().rev().max_by_key(|(_, count)| *count);
                WeaponStats {
                    name: name.to_owned(),
                    kills: kills.len() as u32,
                    deaths: self.duels.iter().filter(|d| !d.won && d.weapon == name).count() as u32,
                    openings: kills.iter().filter(|d| d.opening).count() as u32,
                    games: games.len() as u32,
                    metres: far.get(far.len() / 2).copied(),
                    best: best.map(|(game, count)| ((*game).to_owned(), *count)),
                }
            })
            .collect();
        all.sort_by(|a, b| b.kills.cmp(&a.kills).then(b.deaths.cmp(&a.deaths)).then(a.name.cmp(&b.name)));
        all
    }
}

/// A part of the map, with the member's kills and deaths there.
#[derive(Debug, Clone, PartialEq)]
pub struct Area {
    pub name: String,
    pub kills: u32,
    pub deaths: u32,
}

/// Where the member stood in each of `duels`, by part of the map, busiest first.
pub fn areas<'a>(duels: impl IntoIterator<Item = &'a Duel>, plan: &MapPlan) -> Vec<Area> {
    let mut areas: Vec<Area> = Vec::new();
    for duel in duels {
        let Some(name) = duel.here.and_then(|p| plan.nearest(plan.locate(p.x, p.y))) else { continue };
        let found = areas.iter().position(|a| a.name == name).unwrap_or_else(|| {
            areas.push(Area { name: name.to_owned(), kills: 0, deaths: 0 });
            areas.len() - 1
        });
        if duel.won {
            areas[found].kills += 1;
        } else {
            areas[found].deaths += 1;
        }
    }
    areas.sort_by(|a, b| (b.kills + b.deaths).cmp(&(a.kills + a.deaths)).then(a.name.cmp(&b.name)));
    areas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Api;
    use crate::demo::Demo;
    use crate::model::Period;
    use crate::plan::Place;

    #[test]
    fn the_sample_adds_up_to_its_matches() {
        let api = Api::new(Demo::default());
        for period in Period::ALL {
            let combat = api.combat(period).unwrap();
            let games: Vec<_> = api.matches(0, 200).unwrap().matches.into_iter().filter(Match::competitive).collect();
            let games = &games[..combat.matches as usize];
            assert_eq!(combat.known, combat.matches);
            let weapons = combat.weapons();
            assert_eq!(weapons.iter().map(|w| w.kills).sum::<u32>(), games.iter().map(|g| g.kills).sum::<u32>());
            assert_eq!(weapons.iter().map(|w| w.deaths).sum::<u32>(), games.iter().map(|g| g.deaths).sum::<u32>());
            assert!(weapons.is_sorted_by(|a, b| a.kills >= b.kills));
            assert!(combat.duels.iter().all(|d| d.here.is_some() && d.there.is_some()));
        }
    }

    #[test]
    fn a_weapon_knows_its_best_match_and_usual_distance() {
        let duel = |game: &str, won, x: f64| Duel {
            game: game.into(),
            map: "Bind".into(),
            round: 0,
            at: 0,
            attacking: true,
            won,
            opening: x == 0.0,
            weapon: "Ghost".into(),
            agent: "Jett".into(),
            rival: "Sage".into(),
            here: Some(Point { x: 0.0, y: 0.0 }),
            there: Some(Point { x, y: 0.0 }),
        };
        let duels = vec![duel("a", true, 0.0), duel("b", true, 500.0), duel("b", true, 900.0), duel("b", false, 1.0)];
        let combat = Combat { matches: 2, known: 2, duels };
        let [ghost] = &combat.weapons()[..] else { panic!("one weapon") };
        assert_eq!((ghost.kills, ghost.deaths, ghost.openings, ghost.games), (3, 1, 1, 2));
        assert_eq!((ghost.metres, ghost.best.clone()), (Some(5.0), Some(("b".into(), 2))));
        let places =
            vec![Place { name: "A Main".into(), at: [0.0, 0.0] }, Place { name: "B Main".into(), at: [1.0, 1.0] }];
        let plan = MapPlan { picture: String::new(), scale: [0.001; 2], shift: [0.0; 2], places };
        assert_eq!(areas(&combat.duels, &plan), [Area { name: "A Main".into(), kills: 3, deaths: 1 }]);
    }
}
