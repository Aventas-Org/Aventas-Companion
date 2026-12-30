//! Walks the sample players across the map, along ways worked out beforehand
//! by `crates/app/examples/sample_routes.rs`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::demo_rounds::{Dice, price};
use crate::plan::{Spot, apart, length, walked};
use crate::rounds::{Outcome, Point, Round, Spike, Stand};

type Path = Vec<[i32; 2]>;

#[derive(Deserialize)]
struct Site {
    /// From the attackers' start to the edge of the site, and on into it.
    attack: Vec<Path>,
    enter: Vec<Path>,
    /// From the defenders' start to where they wait, and from there onto it.
    hold: Vec<Path>,
    retake: Vec<Path>,
    /// From waiting here to waiting at each site.
    rotate: Vec<Vec<Path>>,
}

#[derive(Deserialize)]
struct Ways {
    scale: [f64; 2],
    shift: [f64; 2],
    sites: Vec<Site>,
}

static WAYS: LazyLock<BTreeMap<String, Ways>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../fixtures/sample-routes.json")).unwrap_or_default());

/// Kills the sample agents can get without a gun.
const ABILITIES: [(&str, &str); 6] = [
    ("Raze", "Paint Shells"),
    ("Sova", "Hunter's Fury"),
    ("Jett", "Blade Storm"),
    ("Killjoy", "Nanoswarm"),
    ("Breach", "Aftershock"),
    ("Viper", "Snake Bite"),
];

/// Of the map's width, each millisecond. About how fast players run.
const PACE: f32 = 0.000_042;
const FUSE: u32 = 45_000;
const LAST_PLANT: u32 = 98_000;

/// Someone's walks this round, each with when it starts.
type Walks = Vec<(u32, Vec<Spot>)>;

fn where_at(walks: &Walks, at: u32) -> Spot {
    let mut spot = walks[0].1[0];
    for (start, path) in walks.iter().filter(|w| w.0 <= at) {
        let part = (at - start) as f32 * PACE / length(path).max(0.001);
        spot = walked(path, part).last().copied().unwrap_or(spot);
    }
    spot
}

fn path(whole: &Path) -> Vec<Spot> {
    whole.iter().map(|p| p.map(|v| v as f32 / 1_000.0)).collect()
}

pub fn stage(map: &str, agents: &[&str], rounds: &mut [Round], dice: &mut Dice) {
    let Some(ways) = WAYS.get(map) else { return };
    for (index, round) in rounds.iter_mut().enumerate() {
        plant(round, dice);
        for kill in &mut round.kills {
            let ability = ABILITIES.iter().find(|(agent, _)| agents[kill.killer] == *agent);
            // The member's own weapons already add up to their totals.
            if let Some((_, ability)) = ability.filter(|_| kill.killer != 0 && dice.below(9) == 0) {
                kill.weapon = (*ability).into();
            }
        }
        let armour = if index % 12 == 0 { 0 } else { 1_000 };
        round.loadouts = (0..10)
            .map(|p| {
                let gun = round.kills.iter().find(|k| k.killer == p).map(|k| price(&k.weapon)).filter(|v| *v > 0);
                gun.unwrap_or(if armour > 0 { 2_900 } else { 500 }) + armour
            })
            .collect();
        walk(ways, round, dice);
    }
}

/// Decides when the spike went down, if this round had one.
fn plant(round: &mut Round, dice: &mut Dice) {
    let exploded = round.outcome == Outcome::SpikeDetonated;
    let defused = round.outcome == Outcome::SpikeDefused;
    let attacking = |p: usize| (p < 5) == round.attacking;
    let overrun = round.outcome == Outcome::Elimination && round.won == round.attacking && dice.below(3) > 0;
    if !(exploded || defused || overrun) {
        return;
    }
    let last = round.kills.last().map_or(40_000, |k| k.at);
    let standing = |at: u32, side: bool| -> Vec<usize> {
        (0..10).filter(|p| attacking(*p) == side && !round.kills.iter().any(|k| k.victim == *p && k.at <= at)).collect()
    };
    // The first quiet moment that leaves time for everything after it.
    let gap = |i: usize| round.kills.get(i + 1).map_or(6_000, |next| next.at - round.kills[i].at);
    let when = (0..round.kills.len())
        .filter(|&i| gap(i) >= 2_500 && last.saturating_sub(round.kills[i].at) < FUSE - 12_000)
        .map(|i| (round.kills[i].at + 2_000).min(LAST_PLANT))
        .find(|at| !standing(*at, true).is_empty() && (!overrun || *at < last));
    let Some(at) = when.or((!overrun).then_some(last.min(LAST_PLANT - 2_000) + 2_000)) else { return };
    let Some(planter) = dice.pick(&standing(at, true)) else { return };
    round.plant = Some(Spike { at, player: planter, place: None, stands: vec![] });
    if defused {
        let done = (at + 9_000).max(last + 4_000).min(at + FUSE - 500);
        if let Some(player) = dice.pick(&standing(done, false)) {
            round.defuse = Some(Spike { at: done, player, place: None, stands: vec![] });
        }
    }
}

fn walk(ways: &Ways, round: &mut Round, dice: &mut Dice) {
    let target = dice.below(ways.sites.len());
    let site = &ways.sites[target];
    let first = round.kills.first().map_or(30_000, |k| k.at);
    let push = round.plant.as_ref().map_or(first + 6_000, |p| p.at.saturating_sub(6_000).max(first.min(p.at - 1_000)));
    let retake = round.plant.as_ref().map_or(first + 9_000, |p| p.at + 1_500);
    let turn = dice.below(6);
    let all: Vec<Walks> = (0..10)
        .map(|player| {
            let mate = (player % 5 + turn) % site.attack.len();
            let late = dice.below(2_500) as u32;
            if (player < 5) == round.attacking {
                // Someone checks another site before joining.
                return vec![(late, path(&site.attack[mate])), (push + late, path(&site.enter[mate]))];
            }
            let post = if player % 5 < 3 { target } else { (target + 1) % ways.sites.len() };
            let from = &ways.sites[post];
            let hold = mate % from.hold.len();
            let mut walks = vec![(0, path(&from.hold[hold]))];
            if post != target {
                walks.push((first.saturating_sub(4_000) + late, path(&from.rotate[target][hold])));
            }
            walks.push((retake + late, path(&site.retake[hold % site.retake.len()])));
            walks
        })
        .collect();
    // Each walk begins where the one before it ended up.
    let spots = |at: u32| -> Vec<Spot> { all.iter().map(|walks| where_at(walks, at)).collect() };
    let unplace = |spot: Spot| Point {
        x: ((f64::from(spot[1]) - ways.shift[1]) / ways.scale[1]).round(),
        y: ((f64::from(spot[0]) - ways.shift[0]) / ways.scale[0]).round(),
    };
    let fallen: Vec<(u32, usize)> = round.kills.iter().map(|k| (k.at, k.victim)).collect();
    let stands = |at: u32, duel: Option<(usize, usize)>| -> Vec<Stand> {
        let spots = spots(at);
        let gone = |p: usize| fallen.iter().any(|(when, who)| *who == p && *when <= at);
        let alive = (0..10).filter(|p| !gone(*p));
        alive
            .map(|player| {
                let rivals = (0..10).filter(|o| (*o < 5) != (player < 5) && !gone(*o));
                let nearest =
                    rivals.min_by(|a, b| apart(spots[*a], spots[player]).total_cmp(&apart(spots[*b], spots[player])));
                let facing = duel.filter(|(killer, _)| *killer == player).map(|(_, victim)| victim).or(nearest);
                let here = unplace(spots[player]);
                let there = facing.map_or(here, |f| unplace(spots[f]));
                Stand { player, x: here.x, y: here.y, facing: (there.y - here.y).atan2(there.x - here.x) }
            })
            .collect()
    };
    for kill in &mut round.kills {
        kill.fell = Some(unplace(spots(kill.at)[kill.victim]));
        kill.stands = stands(kill.at, Some((kill.killer, kill.victim)));
    }
    let place = round.plant.as_ref().map(|p| unplace(spots(p.at)[p.player]));
    for spike in round.plant.iter_mut().chain(&mut round.defuse) {
        spike.stands = stands(spike.at, None);
        spike.place = place;
        // Whoever defuses it is standing on it.
        if let (Some(place), Some(hands)) = (place, spike.stands.iter_mut().find(|s| s.player == spike.player)) {
            (hands.x, hands.y) = (place.x, place.y);
        }
    }
}
