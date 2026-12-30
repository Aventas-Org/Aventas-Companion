//! Works out how the sample matches' players move on each map, so that the app
//! can show a replay before anyone signs in. Run it again to add a map:
//!
//! `cargo run --release --example sample_routes -- <art folder> > crates/core/fixtures/sample-routes.json`
//!
//! The art folder is the one the app keeps its downloads in.

use std::collections::BTreeMap;

use aventas_core::art::Store;
use aventas_core::plan::{ATTACKER_SPAWN, DEFENDER_SPAWN, Floor, Spot, apart, length, sites};
use serde_json::json;

const MAPS: [&str; 8] = ["Abyss", "Ascent", "Bind", "Haven", "Icebox", "Lotus", "Split", "Sunset"];
/// Places to stand on each side of a site.
const PLACES: usize = 6;

/// A site's letter, ways in, where each side stands and where they end up.
type Found = (String, Vec<Vec<Spot>>, Vec<Spot>, Vec<Spot>, Vec<Spot>);

fn whole(path: &[Spot]) -> Vec<[i32; 2]> {
    path.iter().map(|p| p.map(|v| (v * 1000.0).round() as i32)).collect()
}

/// Up to `count` spots, best first, that aren't on top of each other.
fn spread(mut spots: Vec<(f32, Spot)>, space: f32, count: usize) -> Vec<Spot> {
    spots.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut kept: Vec<Spot> = Vec::new();
    for (_, spot) in spots {
        if kept.len() < count && kept.iter().all(|k| apart(*k, spot) > space) {
            kept.push(spot);
        }
    }
    kept
}

fn main() {
    let store = Store::new(std::env::args().nth(1).expect("the art folder").into());
    let index = store.index().expect("the art index");
    let mut out = BTreeMap::new();
    for map in MAPS {
        let plan = index.map(map).and_then(|m| m.plan.clone()).expect("a map with rounds");
        let png = store.picture(&plan.picture, "original", Some).expect("the map's picture");
        let picture = image::load_from_memory(&png).expect("a picture").to_rgba8();
        let width = picture.width() as usize;
        let floor = Floor::read(&picture, width);
        let spawn = |name| floor.snap(plan.place(name).expect("a spawn"), 0.1).expect("a spawn on the floor");
        let (attackers, defenders) = (spawn(ATTACKER_SPAWN), spawn(DEFENDER_SPAWN));
        let grid = |step: usize| {
            let along = move |v: usize| (v as f32 + 0.5) / step as f32;
            (0..step * step).map(move |i| [along(i % step), along(i / step)])
        };
        let mut found = Vec::new();
        for (letter, middle) in sites(&picture, width, &plan) {
            let near: Vec<Spot> = grid(64)
                .filter(|s| apart(*s, middle) < 0.17 && floor.walkable(*s))
                .filter(|s| floor.snap(*s, 0.0).is_some())
                .collect();
            let mut sided: Vec<(f32, Spot)> = near
                .iter()
                .map(|s| (length(&floor.route(defenders, *s)) - length(&floor.route(attackers, *s)), *s))
                .collect();
            sided.sort_by(|a, b| a.0.total_cmp(&b.0));
            let third = sided.len() / 3;
            let (holding, coming) = (&sided[..third], &sided[sided.len() - third..]);
            let seen = |from: Spot, others: &[(f32, Spot)]| {
                others.iter().filter(|(_, o)| floor.straight(from, *o)).count() as f32
            };
            let rank = |side: &[(f32, Spot)], other: &[(f32, Spot)]| {
                spread(side.iter().map(|(_, s)| (seen(*s, other), *s)).collect(), 0.04, PLACES)
            };
            let (ends, holds) = (rank(coming, holding), rank(holding, coming));
            let inside = near.iter().map(|s| (-apart(*s, middle), *s)).collect();
            let spots = spread(inside, 0.042, PLACES * 2);
            let linked = |a: Spot, b: Spot| floor.straight(a, b) || floor.route(a, b).len() > 2;
            // Different ways in, by the places players name after the site.
            let direct = length(&floor.route(attackers, middle));
            let mut ways: Vec<(f32, Spot)> = plan
                .places
                .iter()
                .filter(|p| p.name.starts_with(&format!("{letter} ")) || p.name.starts_with("Mid"))
                .filter_map(|p| floor.snap(p.at, 0.04))
                .filter(|p| linked(attackers, *p) && linked(*p, middle))
                .map(|p| (length(&floor.route(attackers, p)) + length(&floor.route(p, middle)), p))
                .filter(|(walk, p)| *walk < direct * 1.45 && apart(*p, middle) > 0.12)
                .collect();
            ways.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut chosen: Vec<Spot> = Vec::new();
            for (_, way) in ways {
                if chosen.len() < 3 && chosen.iter().all(|c| apart(*c, way) > 0.13) {
                    chosen.push(way);
                }
            }
            let attack: Vec<_> = ends
                .iter()
                .enumerate()
                .map(|(i, end)| {
                    let Some(way) = chosen.get(i % chosen.len().max(1)) else { return floor.route(attackers, *end) };
                    let mut path = floor.route(attackers, *way);
                    path.pop();
                    path.extend(floor.route(*way, *end));
                    path
                })
                .collect();
            eprintln!(
                "{map} {letter}: {} ways in, {} ends, {} holds, {} spots",
                chosen.len(),
                ends.len(),
                holds.len(),
                spots.len()
            );
            found.push((letter, attack, ends, holds, spots));
        }
        let site = |(letter, attack, ends, holds, spots): &Found| {
            let into = |from: &[Spot], spots: &[Spot]| -> Vec<_> {
                from.iter().zip(spots.iter().cycle()).map(|(a, b)| whole(&floor.route(*a, *b))).collect()
            };
            // From this site's holds to each other site's.
            let rotate: Vec<Vec<_>> = found
                .iter()
                .map(|other| {
                    holds.iter().zip(other.3.iter().cycle()).map(|(a, b)| whole(&floor.route(*a, *b))).collect()
                })
                .collect();
            json!({
                "name": letter,
                "attack": attack.iter().map(|p| whole(p)).collect::<Vec<_>>(),
                "enter": into(ends, &spots[..spots.len() / 2]),
                "hold": holds.iter().map(|h| whole(&floor.route(defenders, *h))).collect::<Vec<_>>(),
                "retake": into(holds, &spots[spots.len() / 2..]),
                "rotate": rotate,
            })
        };
        let sites: Vec<_> = found.iter().map(site).collect();
        out.insert(map, json!({ "scale": plan.scale, "shift": plan.shift, "sites": sites }));
    }
    println!("{}", serde_json::to_string(&out).expect("plain data"));
}
