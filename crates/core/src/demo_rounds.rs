//! Plays out the sample matches round by round, so that every kill adds up to
//! the totals the sample player already has.

use crate::demo_moves;
use crate::model::{Match, MatchResult};
use crate::rounds::{Casts, Hits, Kill, Lobby, LobbyPlayer, Outcome, Round, Side};

const AGENTS: [&str; 14] = [
    "Jett", "Omen", "Sova", "Killjoy", "Raze", "Sage", "Cypher", "Reyna", "Viper", "Clove", "Skye", "Breach", "Gekko",
    "Fade",
];
const RIFLES: [&str; 8] = ["Vandal", "Phantom", "Vandal", "Phantom", "Vandal", "Operator", "Spectre", "Sheriff"];
const PISTOLS: [&str; 4] = ["Ghost", "Classic", "Sheriff", "Ghost"];
/// Nobody meets before crossing the map.
const APPROACH: u32 = 10_000;
/// The first round of each half, where everyone has a pistol.
const HALF: usize = 12;

pub(crate) fn price(weapon: &str) -> u32 {
    match weapon {
        "Ghost" => 500,
        "Sheriff" => 800,
        "Spectre" => 1_600,
        "Vandal" | "Phantom" => 2_900,
        "Operator" => 4_700,
        _ => 0,
    }
}

pub(crate) struct Dice(u64);

impl Dice {
    pub(crate) fn new(seed: &str) -> Self {
        Self(seed.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)) | 1)
    }

    pub(crate) fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) % limit.max(1) as u64) as usize
    }

    pub(crate) fn between(&mut self, low: usize, high: usize) -> usize {
        low + self.below(high - low + 1)
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }

    pub(crate) fn pick<T: Copy>(&mut self, items: &[T]) -> Option<T> {
        items.get(self.below(items.len())).copied()
    }
}

/// How a round went before anyone is named.
struct Plan {
    won: bool,
    attacking: bool,
    outcome: Outcome,
    allies_dead: usize,
    enemies_dead: usize,
    my_kills: usize,
    i_die: bool,
}

fn plans(game: &Match, dice: &mut Dice) -> Vec<Plan> {
    let ahead = game.result == MatchResult::Victory;
    // The winner takes the last round, so nobody gets there early.
    let (wins, losses) = (game.rounds_won as usize, game.rounds_lost as usize);
    let mut order = vec![true; wins.saturating_sub(usize::from(ahead))];
    order.extend(vec![false; losses.saturating_sub(usize::from(!ahead))]);
    dice.shuffle(&mut order);
    order.push(ahead);

    let deaths = game.deaths as usize;
    let starts_attacking = dice.below(2) == 0;
    let mut wiped = 0;
    let mut plans: Vec<Plan> = order
        .into_iter()
        .enumerate()
        .map(|(index, won)| {
            let attacking = starts_attacking == (index < HALF);
            // Losing to an elimination means the member died too.
            let mut elimination = dice.below(10) < 6;
            if !won {
                elimination &= wiped < deaths;
                wiped += usize::from(elimination);
            }
            let outcome = match (elimination, won == attacking) {
                (true, _) => Outcome::Elimination,
                (_, true) => Outcome::SpikeDetonated,
                _ if dice.below(3) == 0 => Outcome::TimeExpired,
                _ => Outcome::SpikeDefused,
            };
            let losers = if elimination { 5 } else { dice.between(2, 4) };
            let winners = dice.between(0, 4);
            let (allies_dead, enemies_dead) = if won { (winners, losers) } else { (losers, winners) };
            Plan { won, attacking, outcome, allies_dead, enemies_dead, my_kills: 0, i_die: allies_dead == 5 }
        })
        .collect();

    let mut open: Vec<usize> = (0..plans.len()).filter(|&i| !plans[i].i_die).collect();
    dice.shuffle(&mut open);
    for i in open.into_iter().take(deaths.saturating_sub(wiped)) {
        plans[i].i_die = true;
        plans[i].allies_dead = plans[i].allies_dead.max(1);
    }
    for _ in 0..game.kills {
        let room: Vec<usize> = (0..plans.len()).filter(|&i| plans[i].my_kills < plans[i].enemies_dead.min(4)).collect();
        if let Some(i) = dice.pick(&room) {
            plans[i].my_kills += 1;
        }
    }
    plans
}

/// Who killed whom, in order. The member is 0, allies 1 to 4, enemies 5 to 9.
fn exchange(plan: &Plan, dice: &mut Dice, strict: bool) -> Option<Vec<(usize, usize)>> {
    let mut mates = [1, 2, 3, 4];
    let mut enemies = [5, 6, 7, 8, 9];
    dice.shuffle(&mut mates);
    dice.shuffle(&mut enemies);
    let mut fallen: Vec<usize> = enemies[..plan.enemies_dead].to_vec();
    fallen.extend(&mates[..plan.allies_dead - usize::from(plan.i_die)]);
    fallen.extend(plan.i_die.then_some(0));
    dice.shuffle(&mut fallen);

    let my_end = fallen.iter().position(|&v| v == 0).unwrap_or(fallen.len());
    let mut chances: Vec<usize> = (0..my_end).filter(|&i| fallen[i] >= 5).collect();
    dice.shuffle(&mut chances);
    if chances.len() < plan.my_kills {
        return None;
    }
    let mine = &chances[..plan.my_kills];
    let mut kills = Vec::new();
    for (i, &victim) in fallen.iter().enumerate() {
        let killer = if mine.contains(&i) {
            0
        } else {
            let side = if victim >= 5 { 1..5 } else { 5..10 };
            let standing: Vec<usize> = side.clone().filter(|p| !fallen[..i].contains(p)).collect();
            match dice.pick(&standing) {
                Some(killer) => killer,
                None if strict => return None,
                // Something thrown before they fell.
                None => dice.between(side.start, side.end - 1),
            }
        };
        kills.push((killer, victim));
    }
    Some(kills)
}

pub fn play(game: &Match) -> Lobby {
    let dice = &mut Dice::new(&game.id);
    let mut allies: Vec<&str> = AGENTS.into_iter().filter(|a| *a != game.agent).collect();
    let mut enemies = AGENTS.to_vec();
    dice.shuffle(&mut allies);
    dice.shuffle(&mut enemies);
    let mut agents = vec![game.agent.as_str()];
    agents.extend(&allies[..4]);
    agents.extend(&enemies[..5]);

    let mut rounds: Vec<Round> = Vec::new();
    for (index, plan) in plans(game, dice).iter().enumerate() {
        let pistols = index % HALF == 0;
        let guns: Vec<&str> =
            (0..10).map(|_| dice.pick(if pistols { &PISTOLS } else { &RIFLES }).unwrap_or("Classic")).collect();
        let kills = (0..400)
            .find_map(|_| exchange(plan, dice, true))
            .or_else(|| (0..400).find_map(|_| exchange(plan, dice, false)))
            .unwrap_or_default();
        let mut at = dice.between(9_000, 28_000) as u32 + APPROACH;
        let kills = kills
            .into_iter()
            .map(|(killer, victim)| {
                at += dice.between(700, 9_000) as u32;
                Kill { at, killer, victim, weapon: guns[killer].into(), ..Kill::default() }
            })
            .collect();
        let spent = price(guns[0]) + if pistols { 0 } else { 1_000 };
        let Plan { won, attacking, outcome, .. } = *plan;
        rounds.push(Round { won, outcome, attacking, kills, spent: Some(spent), ..Round::default() });
    }
    assists(game, &mut rounds, dice);
    // Dice of its own, so movement never changes who killed whom.
    let moves = &mut Dice::new(&format!("{} on {}", game.id, game.map));
    demo_moves::stage(&game.map, &agents, &mut rounds, moves);
    let players = agents.iter().enumerate().map(|(at, agent)| row(game, &rounds, at, agent, dice)).collect();

    let shots = (game.adr * rounds.len() as f64 / 48.0).round().max(1.0);
    let head = (shots * game.headshot_percent / 100.0).round();
    let leg = ((shots - head) * 0.12).round();
    let hits = Hits { head: head as u32, body: (shots - head - leg) as u32, leg: leg as u32 };
    Lobby { players, rounds, hits: Some(hits) }
}

fn assists(game: &Match, rounds: &mut [Round], dice: &mut Dice) {
    let mut chances: Vec<(usize, usize)> = Vec::new();
    for (r, round) in rounds.iter_mut().enumerate() {
        for (k, kill) in round.kills.iter_mut().enumerate() {
            if (1..5).contains(&kill.killer) {
                chances.push((r, k));
            }
            let side = if kill.killer < 5 { 1..5 } else { 5..10 };
            let helper = dice.between(side.start, side.end - 1);
            if helper != kill.killer && dice.below(10) < 4 {
                kill.assists.push(helper);
            }
        }
    }
    dice.shuffle(&mut chances);
    for (r, k) in chances.into_iter().take(game.assists as usize) {
        rounds[r].kills[k].assists.push(0);
    }
}

fn row(game: &Match, rounds: &[Round], at: usize, agent: &str, dice: &mut Dice) -> LobbyPlayer {
    let all = || rounds.iter().flat_map(|r| &r.kills);
    let kills = all().filter(|k| k.killer == at).count() as u32;
    let assists = all().filter(|k| k.assists.contains(&at)).count() as u32;
    let damage = f64::from(kills) * 138.0 + f64::from(assists) * 32.0 + dice.between(120, 420) as f64;
    let adr = (damage / rounds.len() as f64).round();
    let you = at == 0;
    LobbyPlayer {
        name: None,
        agent: agent.into(),
        side: if at < 5 { Side::Ally } else { Side::Enemy },
        you,
        kills,
        deaths: all().filter(|k| k.victim == at).count() as u32,
        assists,
        acs: if you { game.acs } else { (adr * 1.12 + f64::from(kills) * 68.0 / rounds.len() as f64).round() },
        adr: if you { game.adr } else { adr },
        headshot_percent: if you { game.headshot_percent } else { dice.between(14, 33) as f64 },
        casts: Some({
            let played = rounds.len();
            let mut some = |low, high| (played * dice.between(low, high) / 100) as u32;
            Casts { grenade: some(35, 90), ability1: some(40, 110), ability2: some(45, 120), ultimate: some(12, 24) }
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Api;
    use crate::demo::Demo;

    #[test]
    fn every_sample_match_adds_up() {
        let api = Api::new(Demo::default());
        for game in api.matches(0, 200).unwrap().matches {
            let lobby = api.match_detail(&game.id).unwrap().lobby.expect("sample matches have their rounds");
            let id = &game.id;
            assert!(lobby.sound(), "{id}");
            let me = &lobby.players[0];
            assert!(me.you && me.agent == game.agent);
            assert_eq!((me.kills, me.deaths, me.assists), (game.kills, game.deaths, game.assists), "{id}");
            let won = lobby.rounds.iter().filter(|r| r.won).count() as u32;
            assert_eq!((won, lobby.rounds.len() as u32), (game.rounds_won, game.rounds_won + game.rounds_lost));
            assert_eq!(lobby.weapons().iter().map(|w| w.1).sum::<u32>(), game.kills);
            let (attack, defence) = (lobby.half(true), lobby.half(false));
            assert_eq!(attack.kills + defence.kills, game.kills);
            assert_eq!(attack.deaths + defence.deaths, game.deaths);
            for round in &lobby.rounds {
                assert!(round.kills.is_sorted_by_key(|k| k.at));
                let mut fallen: Vec<_> = round.kills.iter().map(|k| k.victim).collect();
                fallen.sort_unstable();
                fallen.dedup();
                assert_eq!(fallen.len(), round.kills.len(), "{id}: nobody dies twice");
                assert!(round.kills.iter().all(|k| (k.killer < 5) != (k.victim < 5) && !k.assists.contains(&k.killer)));
                if round.outcome == Outcome::Elimination {
                    let losers = if round.won { 5..10 } else { 0..5 };
                    assert_eq!(fallen.iter().filter(|p| losers.contains(*p)).count(), 5, "{id}");
                }
            }
        }
    }
}
