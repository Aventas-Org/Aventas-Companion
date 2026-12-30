//! A map seen from above: where a point in the game lies on its picture, what
//! each part is called, and the way round its walls.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// A point on the picture, from 0 at the top left to 1 at the bottom right.
pub type Spot = [f32; 2];

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// As players say it, such as "A Main".
    pub name: String,
    pub at: Spot,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapPlan {
    pub picture: String,
    /// The game's own multipliers and offsets, for across and down.
    pub scale: [f64; 2],
    pub shift: [f64; 2],
    pub places: Vec<Place>,
}

pub const ATTACKER_SPAWN: &str = "Attacker Spawn";
pub const DEFENDER_SPAWN: &str = "Defender Spawn";

impl MapPlan {
    /// The picture is turned a quarter against the game, so x and y swap.
    pub fn locate(&self, x: f64, y: f64) -> Spot {
        [(y * self.scale[0] + self.shift[0]) as f32, (x * self.scale[1] + self.shift[1]) as f32]
    }

    /// Where a view angle points on the picture.
    pub fn look(&self, radians: f64) -> [f32; 2] {
        [(radians.sin() * self.scale[0].signum()) as f32, (radians.cos() * self.scale[1].signum()) as f32]
    }

    pub fn place(&self, name: &str) -> Option<Spot> {
        self.places.iter().find(|p| p.name == name).map(|p| p.at)
    }

    /// What players call the part of the map around `at`.
    pub fn nearest(&self, at: Spot) -> Option<&str> {
        self.places.iter().min_by(|a, b| apart(a.at, at).total_cmp(&apart(b.at, at))).map(|p| p.name.as_str())
    }
}

pub fn apart(a: Spot, b: Spot) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Cells along each side of the floor.
const SIDE: usize = 256;
/// Keeping this many cells off a wall looks like walking, not hugging it.
const CLEAR: u8 = 3;

/// Where players can walk, read off the map's picture.
pub struct Floor {
    /// 0 for walls and outside, otherwise cells to the nearest wall.
    room: Vec<u8>,
}

fn cell(at: Spot) -> usize {
    let along = |v: f32| ((v * SIDE as f32) as usize).min(SIDE - 1);
    along(at[1]) * SIDE + along(at[0])
}

fn center(cell: usize) -> Spot {
    let along = |v: usize| (v as f32 + 0.5) / SIDE as f32;
    [along(cell % SIDE), along(cell / SIDE)]
}

/// The cells touching `cell`, and whether each is on a diagonal.
fn around(cell: usize) -> impl Iterator<Item = (usize, bool)> {
    let (x, y) = ((cell % SIDE) as i32, (cell / SIDE) as i32);
    let steps = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
    steps.into_iter().filter_map(move |(dx, dy)| {
        let (x, y) = (x + dx, y + dy);
        let inside = |v: i32| (0..SIDE as i32).contains(&v);
        (inside(x) && inside(y)).then(|| (y as usize * SIDE + x as usize, dx != 0 && dy != 0))
    })
}

impl Floor {
    /// `rgba` is a square picture: solid greys for floor, white for walls and
    /// teal for the teleporters' arrows.
    pub fn read(rgba: &[u8], width: usize) -> Self {
        let mut solid = vec![0_u32; SIDE * SIDE];
        let mut seen = vec![0_u32; SIDE * SIDE];
        for (at, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (at % width * SIDE / width, (at / width * SIDE / width).min(SIDE - 1));
            let [r, g, b, a] = [pixel[0], pixel[1], pixel[2], pixel[3]];
            let floor = a > 200 && r < 225 && g.abs_diff(r) < 40 && b.abs_diff(r) < 60;
            seen[y * SIDE + x] += 1;
            solid[y * SIDE + x] += u32::from(floor);
        }
        let open = solid.iter().zip(&seen).map(|(solid, seen)| *seen > 0 && solid * 4 >= seen * 3);
        Self::open(open.collect())
    }

    fn open(open: Vec<bool>) -> Self {
        let mut room: Vec<u8> = open.iter().map(|open| if *open { CLEAR } else { 0 }).collect();
        for ring in 1..CLEAR {
            let near = |c: usize| around(c).any(|(n, _)| room[n] == ring - 1);
            let edge: Vec<usize> = (0..room.len()).filter(|&c| room[c] == CLEAR && near(c)).collect();
            for cell in edge {
                room[cell] = ring;
            }
        }
        Self { room }
    }

    pub fn walkable(&self, at: Spot) -> bool {
        self.room[cell(at)] > 0
    }

    /// The closest floor to `at`, unless that is further than `within`.
    pub fn snap(&self, at: Spot, within: f32) -> Option<Spot> {
        if self.walkable(at) {
            return Some(at);
        }
        let open = (0..self.room.len()).filter(|&c| self.room[c] > 1).map(center);
        open.min_by(|a, b| apart(*a, at).total_cmp(&apart(*b, at))).filter(|found| apart(*found, at) <= within)
    }

    /// Whether a straight walk between two points stays on the floor.
    pub fn straight(&self, from: Spot, to: Spot) -> bool {
        let steps = (apart(from, to) * SIDE as f32 * 2.0).ceil().max(1.0) as usize;
        (0..=steps).all(|step| self.walkable(between(from, to, step as f32 / steps as f32)))
    }

    /// The shortest walk, with both ends included. A straight line when the
    /// picture shows no way, as with teleporters and ropes.
    pub fn route(&self, from: Spot, to: Spot) -> Vec<Spot> {
        if self.straight(from, to) {
            return vec![from, to];
        }
        let near = 0.05;
        let ends = self.snap(from, near).zip(self.snap(to, near));
        let Some(cells) = ends.and_then(|(a, b)| self.search(cell(a), cell(b))) else { return vec![from, to] };
        // Drop every corner that can be cut without touching a wall.
        let mut path = vec![from];
        let mut at = 0;
        while at + 1 < cells.len() {
            let last = path[path.len() - 1];
            let next = (at + 1..cells.len()).rev().find(|&i| self.straight(last, center(cells[i]))).unwrap_or(at + 1);
            path.push(center(cells[next]));
            at = next;
        }
        path.pop();
        path.push(to);
        path
    }

    fn search(&self, from: usize, to: usize) -> Option<Vec<usize>> {
        let left = |c: usize| {
            let (dx, dy) = ((c % SIDE).abs_diff(to % SIDE), (c / SIDE).abs_diff(to / SIDE));
            (10 * dx.max(dy) + 4 * dx.min(dy)) as u32
        };
        let mut best = vec![u32::MAX; self.room.len()];
        let mut came = vec![usize::MAX; self.room.len()];
        let mut queue = BinaryHeap::from([Reverse((left(from), from))]);
        best[from] = 0;
        while let Some(Reverse((guess, here))) = queue.pop() {
            if here == to {
                let mut path = vec![to];
                while path[path.len() - 1] != from {
                    path.push(came[path[path.len() - 1]]);
                }
                path.reverse();
                return Some(path);
            }
            if guess > best[here] + left(here) {
                continue;
            }
            for (next, slanted) in around(here).filter(|(n, _)| self.room[*n] > 0) {
                let step = if slanted { 14 } else { 10 };
                let cost = best[here] + step + 6 * u32::from(CLEAR - self.room[next]);
                if cost < best[next] {
                    best[next] = cost;
                    came[next] = here;
                    queue.push(Reverse((cost + left(next), next)));
                }
            }
        }
        None
    }
}

pub fn between(from: Spot, to: Spot, part: f32) -> Spot {
    [from[0] + (to[0] - from[0]) * part, from[1] + (to[1] - from[1]) * part]
}

pub fn length(path: &[Spot]) -> f32 {
    path.windows(2).map(|pair| apart(pair[0], pair[1])).sum()
}

/// The bomb sites, which the picture tints yellow: each one's letter and middle.
pub fn sites(rgba: &[u8], width: usize, plan: &MapPlan) -> Vec<(String, Spot)> {
    let mut sites: Vec<(String, Spot, [f64; 3])> = Vec::new();
    for place in &plan.places {
        if let Some(letter) = place.name.strip_suffix(" Site") {
            sites.push((letter.to_owned(), place.at, [0.0; 3]));
        }
    }
    let tinted = |p: &[u8]| p[3] > 200 && p[0].saturating_sub(p[2]) > 20;
    for (at, _) in rgba.as_chunks::<4>().0.iter().enumerate().filter(|(_, p)| tinted(p.as_slice())) {
        let spot = [(at % width) as f32 / width as f32, (at / width) as f32 / width as f32];
        let closest = sites.iter_mut().min_by(|a, b| apart(a.1, spot).total_cmp(&apart(b.1, spot)));
        if let Some((_, _, sum)) = closest {
            *sum = [sum[0] + f64::from(spot[0]), sum[1] + f64::from(spot[1]), sum[2] + 1.0];
        }
    }
    let middle = |(letter, at, [x, y, n]): (String, Spot, [f64; 3])| {
        (letter, if n > 0.0 { [(x / n) as f32, (y / n) as f32] } else { at })
    };
    sites.into_iter().map(middle).collect()
}

/// The first `part` of a walk, 0 to 1. Its last point is where that ends.
pub fn walked(path: &[Spot], part: f32) -> Vec<Spot> {
    let mut left = length(path) * part.clamp(0.0, 1.0);
    let mut done: Vec<Spot> = path.first().copied().into_iter().collect();
    for pair in path.windows(2) {
        let step = apart(pair[0], pair[1]);
        if step >= left {
            done.push(between(pair[0], pair[1], if step > 0.0 { left / step } else { 0.0 }));
            break;
        }
        left -= step;
        done.push(pair[1]);
    }
    done
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Everything is floor but a wall down the middle with a gap at the bottom.
    fn split() -> Floor {
        let mut rgba = [118, 118, 118, 255].repeat(SIDE * SIDE);
        for y in 0..200 {
            for x in 126..130 {
                rgba[(y * SIDE + x) * 4..][..4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
        Floor::read(&rgba, SIDE)
    }

    #[test]
    fn routes_go_round_walls() {
        let floor = split();
        let (left, right) = ([0.2, 0.2], [0.8, 0.2]);
        assert!(!floor.straight(left, right) && !floor.walkable([0.5, 0.2]));
        let route = floor.route(left, right);
        assert_eq!((route[0], route[route.len() - 1]), (left, right));
        assert!(route.iter().any(|p| p[1] > 0.78), "{route:?}");
        assert!(route.windows(2).all(|p| floor.straight(p[0], p[1])), "{route:?}");
        assert!(route.len() < 8, "corners are cut: {route:?}");
        assert!(length(&route) > 1.2);
        assert_eq!(floor.route(left, [0.3, 0.3]).len(), 2);
    }

    #[test]
    fn a_place_inside_a_wall_moves_to_the_floor() {
        let floor = split();
        assert!(floor.walkable(floor.snap([0.5, 0.3], 0.05).unwrap()));
        assert_eq!(floor.snap([0.5, 0.3], 0.001), None);
    }

    #[test]
    fn walks_stop_part_way() {
        let path = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5]];
        assert_eq!(walked(&path, 0.75), [[0.0, 0.0], [0.5, 0.0], [0.5, 0.25]]);
        assert_eq!(walked(&path, 1.0).last(), Some(&[0.5, 0.5]));
        assert_eq!(walked(&path, 0.0).last(), Some(&[0.0, 0.0]));
    }

    #[test]
    fn game_points_land_on_the_picture() {
        // Riot's figures for Bind.
        let places =
            vec![Place { name: "A Site".into(), at: [0.7, 0.3] }, Place { name: "B Long".into(), at: [0.2, 0.5] }];
        let plan = MapPlan { picture: String::new(), scale: [5.9e-5, -5.9e-5], shift: [0.576941, 0.967566], places };
        let at = plan.locate(11_066.0, 2_300.0);
        assert!((at[0] - 0.7126).abs() < 1e-3 && (at[1] - 0.3147).abs() < 1e-3, "{at:?}");
        assert_eq!(plan.nearest(at), Some("A Site"));
        // Looking along the game's x is up the picture.
        assert_eq!(plan.look(0.0), [0.0, -1.0]);
    }
}
