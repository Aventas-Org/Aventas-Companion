//! A round played back over its map.
//!
//! Riot records where everyone stood at each kill, plant and defuse, and
//! nothing in between. Between two of those moments players are walked along
//! the shortest way round the walls, and `Seen::Guessed` says so.

use crate::plan::{ATTACKER_SPAWN, DEFENDER_SPAWN, Floor, MapPlan, Spot, between, length, walked};
use crate::rounds::{Lobby, Point, Round, Side, Stand};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Happened {
    /// A position in [`Round::kills`].
    Kill(usize),
    Plant,
    Defuse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub at: u32,
    pub what: Happened,
    /// Allies and enemies alive just after it.
    pub alive: [usize; 2],
}

/// Everything that happened, in order.
pub fn moments(lobby: &Lobby, round: &Round) -> Vec<Moment> {
    let kills = round.kills.iter().enumerate().map(|(i, k)| (k.at, Happened::Kill(i)));
    let plant = round.plant.iter().map(|s| (s.at, Happened::Plant));
    let defuse = round.defuse.iter().map(|s| (s.at, Happened::Defuse));
    let mut all: Vec<_> = kills.chain(plant).chain(defuse).collect();
    all.sort_by_key(|(at, _)| *at);
    let mut down = vec![false; lobby.players.len()];
    all.into_iter()
        .map(|(at, what)| {
            // Anyone recorded standing has been brought back.
            for stand in stands(round, what) {
                down[stand.player] = false;
            }
            if let Happened::Kill(i) = what {
                down[round.kills[i].victim] = true;
            }
            let count = |side| lobby.players.iter().zip(&down).filter(|(p, d)| p.side == side && !**d).count();
            Moment { at, what, alive: [count(Side::Ally), count(Side::Enemy)] }
        })
        .collect()
}

pub fn stands(round: &Round, what: Happened) -> &[Stand] {
    match what {
        Happened::Kill(i) => round.kills.get(i).map_or(&[], |k| &k.stands),
        Happened::Plant => round.plant.as_ref().map_or(&[], |s| &s.stands),
        Happened::Defuse => round.defuse.as_ref().map_or(&[], |s| &s.stands),
    }
}

/// Whether the round has positions to draw at all.
pub fn mapped(round: &Round) -> bool {
    round.kills.iter().any(|k| !k.stands.is_empty()) || round.plant.iter().any(|s| !s.stands.is_empty())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seen {
    /// Riot recorded this.
    Recorded(Spot),
    Guessed(Spot),
    Fallen(Spot),
}

struct Fix {
    at: u32,
    spot: Spot,
    /// Unknown at the start and for whoever just died.
    look: Option<[f32; 2]>,
    dies: bool,
    /// The way here from the fix before, empty for the first.
    way: Vec<Spot>,
}

/// One player's way through the round.
#[derive(Default)]
struct Track(Vec<Fix>);

pub struct Tape {
    tracks: Vec<Track>,
    pub plant: Option<Spot>,
}

impl Tape {
    pub fn new(lobby: &Lobby, round: &Round, plan: &MapPlan, floor: &Floor) -> Self {
        let place = |p: Point| plan.locate(p.x, p.y);
        let start = |player: usize| {
            let attacks = (lobby.side(player) == Some(Side::Ally)) == round.attacking;
            let spawn = plan.place(if attacks { ATTACKER_SPAWN } else { DEFENDER_SPAWN })?;
            let spawn = floor.snap(spawn, 0.05)?;
            // Side by side, not on top of each other.
            let angle = (player % 5) as f32 * std::f32::consts::TAU / 5.0;
            let beside = [spawn[0] + angle.cos() * 0.025, spawn[1] + angle.sin() * 0.025];
            Some(if floor.straight(spawn, beside) { beside } else { spawn })
        };
        let mut tracks: Vec<Track> = (0..lobby.players.len())
            .map(|player| {
                let first = |spot| Fix { at: 0, spot, look: None, dies: false, way: vec![] };
                Track(start(player).map(first).into_iter().collect())
            })
            .collect();
        for moment in moments(lobby, round) {
            let mut add = |player: usize, spot: Spot, look: Option<[f32; 2]>, dies: bool| {
                let track = &mut tracks[player].0;
                let last = track.last();
                let way = last.map_or(vec![], |last| floor.route(last.spot, spot));
                track.push(Fix { at: moment.at, spot, look, dies, way });
            };
            let victim = match moment.what {
                Happened::Kill(i) => Some(&round.kills[i]),
                _ => None,
            };
            for stand in stands(round, moment.what) {
                if victim.is_none_or(|kill| kill.victim != stand.player) {
                    let spot = plan.locate(stand.x, stand.y);
                    add(stand.player, spot, Some(plan.look(stand.facing)), false);
                }
            }
            if let Some(kill) = victim
                && let Some(fell) = kill.fell
            {
                add(kill.victim, place(fell), None, true);
            }
        }
        Self { tracks, plant: round.plant.as_ref().and_then(|s| s.place).map(place) }
    }

    /// The fixes either side of `at`.
    fn around(&self, player: usize, at: u32) -> Option<(&Fix, Option<&Fix>)> {
        let track = &self.tracks.get(player)?.0;
        let next = track.partition_point(|fix| fix.at <= at);
        Some((track.get(next.checked_sub(1)?)?, track.get(next)))
    }

    pub fn seen(&self, player: usize, at: u32) -> Option<Seen> {
        let (last, next) = self.around(player, at)?;
        if last.dies {
            return Some(Seen::Fallen(last.spot));
        }
        if last.at == at && at > 0 {
            return Some(Seen::Recorded(last.spot));
        }
        let Some(next) = next else { return Some(Seen::Guessed(last.spot)) };
        let part = (at - last.at) as f32 / (next.at - last.at).max(1) as f32;
        Some(Seen::Guessed(walked(&next.way, part).last().copied().unwrap_or(last.spot)))
    }

    /// Which way a player looks, turning from one recorded view to the next.
    pub fn look(&self, player: usize, at: u32) -> Option<[f32; 2]> {
        let (last, next) = self.around(player, at)?;
        let Some(next) = next.filter(|_| last.at != at || at == 0) else { return last.look };
        let part = (at - last.at) as f32 / (next.at - last.at).max(1) as f32;
        let done = walked(&next.way, part);
        // People look where they are going, then at whatever comes next.
        let ahead = done.last().zip(next.way.get(done.len() - 1)).map(|(a, b)| [b[0] - a[0], b[1] - a[1]]);
        let (from, to) = match (part < 0.8, ahead.filter(|_| length(&next.way) > 0.02)) {
            (true, Some(ahead)) => return unit(ahead).or(last.look),
            (_, ahead) => (ahead.and_then(unit).or(last.look), next.look),
        };
        match (from, to) {
            (Some(from), Some(to)) => unit(between(from, to, ((part - 0.8) / 0.2).clamp(0.0, 1.0))).or(Some(to)),
            (from, to) => to.or(from),
        }
    }

    /// The way a player came, up to `at`: from `since`, or from the start.
    pub fn trail(&self, player: usize, since: u32, at: u32) -> Vec<Spot> {
        let mut trail: Vec<Spot> = Vec::new();
        let Some(track) = self.tracks.get(player) else { return trail };
        for pair in track.0.windows(2) {
            let (last, next) = (&pair[0], &pair[1]);
            if next.at <= since || last.at >= at || last.dies {
                continue;
            }
            let part = (at.min(next.at) - last.at) as f32 / (next.at - last.at).max(1) as f32;
            trail.extend(walked(&next.way, part));
        }
        trail.dedup();
        trail
    }
}

fn unit(v: [f32; 2]) -> Option<[f32; 2]> {
    let size = v[0].hypot(v[1]);
    (size > 1e-6).then(|| [v[0] / size, v[1] / size])
}

/// How far apart a kill's two players were, in metres.
pub fn metres(round: &Round, kill: usize) -> Option<u32> {
    let kill = round.kills.get(kill)?;
    let fell = kill.fell?;
    let from = kill.stands.iter().find(|s| s.player == kill.killer)?;
    Some(((from.x - fell.x).hypot(from.y - fell.y) / 100.0).round() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Api;
    use crate::demo::Demo;
    use crate::plan::{Place, apart};
    use crate::rounds::{Kill, LobbyPlayer, Outcome, Spike};

    fn plan() -> MapPlan {
        let place = |name: &str, at| Place { name: name.into(), at };
        let places = vec![place(ATTACKER_SPAWN, [0.1, 0.5]), place(DEFENDER_SPAWN, [0.9, 0.5])];
        MapPlan { picture: String::new(), scale: [0.001, 0.001], shift: [0.0, 0.0], places }
    }

    fn floor() -> Floor {
        Floor::read(&[118, 118, 118, 255].repeat(256 * 256), 256)
    }

    fn player(side: Side, you: bool) -> LobbyPlayer {
        let none = (0, 0, 0);
        LobbyPlayer {
            name: None,
            agent: "Jett".into(),
            side,
            you,
            kills: none.0,
            deaths: none.1,
            assists: none.2,
            acs: 0.0,
            adr: 0.0,
            headshot_percent: 0.0,
            casts: None,
        }
    }

    fn stand(player: usize, x: f64, y: f64) -> Stand {
        Stand { player, x, y, facing: 0.0 }
    }

    /// The member kills one enemy, plants, then falls to the other.
    fn round() -> (Lobby, Round) {
        let point = |x, y| Some(Point { x, y });
        let kill = |at, killer, victim, stands, fell| Kill { at, killer, victim, stands, fell, ..Kill::default() };
        let round = Round {
            outcome: Outcome::Elimination,
            attacking: true,
            kills: vec![
                kill(10_000, 0, 1, vec![stand(0, 500.0, 300.0), stand(2, 500.0, 900.0)], point(500.0, 700.0)),
                kill(30_000, 2, 0, vec![stand(2, 500.0, 700.0)], point(500.0, 500.0)),
            ],
            plant: Some(Spike {
                at: 20_000,
                player: 0,
                place: point(500.0, 500.0),
                stands: vec![stand(0, 500.0, 500.0), stand(2, 500.0, 900.0)],
            }),
            ..Round::default()
        };
        let players = vec![player(Side::Ally, true), player(Side::Enemy, false), player(Side::Enemy, false)];
        (Lobby { players, rounds: vec![round.clone()], hits: None }, round)
    }

    #[test]
    fn players_are_where_riot_saw_them_and_walk_between() {
        let (lobby, round) = round();
        let tape = Tape::new(&lobby, &round, &plan(), &floor());
        // The game's x runs down the picture and its y across.
        assert_eq!(tape.seen(0, 10_000), Some(Seen::Recorded([0.3, 0.5])));
        let Some(Seen::Guessed([x, _])) = tape.seen(0, 15_000) else { panic!("between two moments") };
        assert!((x - 0.4).abs() < 1e-3);
        let Some(Seen::Guessed(start)) = tape.seen(0, 0) else { panic!("in spawn") };
        assert!(apart(start, [0.1, 0.5]) < 0.03);
        assert_eq!(tape.seen(1, 10_000), Some(Seen::Fallen([0.7, 0.5])));
        assert_eq!(tape.seen(0, 30_000), Some(Seen::Fallen([0.5, 0.5])));
        assert_eq!(tape.plant, Some([0.5, 0.5]));
        assert_eq!(metres(&round, 0), Some(4));
    }

    #[test]
    fn trails_cover_only_the_time_asked_for() {
        let (lobby, round) = round();
        let tape = Tape::new(&lobby, &round, &plan(), &floor());
        assert!(length(&tape.trail(0, 0, 20_000)) > 0.36);
        assert!((length(&tape.trail(0, 10_000, 20_000)) - 0.2).abs() < 1e-3);
        assert!(tape.trail(1, 10_000, 30_000).is_empty(), "the dead don't walk");
    }

    #[test]
    fn everyone_is_counted_at_each_moment() {
        let (lobby, round) = round();
        let all = moments(&lobby, &round);
        assert_eq!(all.iter().map(|m| m.alive).collect::<Vec<_>>(), [[1, 1], [1, 1], [0, 1]]);
        assert_eq!(all[1].what, Happened::Plant);
    }

    #[test]
    fn sample_rounds_can_all_be_replayed() {
        let api = Api::new(Demo::default());
        let mut planted = 0;
        for game in api.matches(0, 200).unwrap().matches {
            let lobby = api.match_detail(&game.id).unwrap().lobby.unwrap();
            for round in &lobby.rounds {
                assert!(mapped(round), "{}", game.map);
                let all = moments(&lobby, round);
                for moment in &all {
                    let stands = stands(round, moment.what);
                    assert_eq!(stands.len(), moment.alive.iter().sum::<usize>(), "{} {moment:?}", game.id);
                }
                let last = all.last().unwrap();
                match round.outcome {
                    Outcome::SpikeDefused => assert_eq!(last.what, Happened::Defuse, "{}", game.id),
                    Outcome::SpikeDetonated => assert!(round.plant.is_some(), "{}", game.id),
                    Outcome::TimeExpired => assert!(round.plant.is_none()),
                    _ => assert!(matches!(last.what, Happened::Kill(_)), "{}", game.id),
                }
                if let Some(spike) = &round.plant {
                    planted += 1;
                    let attacker = (lobby.players[spike.player].side == Side::Ally) == round.attacking;
                    assert!(attacker && last.at <= spike.at + 45_000, "{} {}", game.id, last.at - spike.at);
                }
            }
        }
        assert!(planted > 100);
    }
}
