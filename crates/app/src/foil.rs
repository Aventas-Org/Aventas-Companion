//! The player's own card, held in space: it leans towards the pointer, turns
//! over, and its foil catches the light as it moves.

use std::f32::consts::{PI, TAU};

use aventas_core::model::RankRef;
use aventas_core::rank::{TIER_POINTS, TIERS, ladder};
use eframe::egui::{Color32, ColorImage, Mesh, Pos2, Rect, Shape, TextureHandle, Ui, Vec2, ecolor::Hsva, pos2, vec2};

use crate::share::{Card, SIZE};
use crate::stage;

/// Corner radius as a share of the card's width.
const ROUND: f32 = 0.055;

/// Both sides, drawn in the background once the player's stats are in.
#[derive(Default)]
pub struct Faces {
    /// What the pictures show, or will.
    pub wanted: Option<Card>,
    pub front: Option<TextureHandle>,
    pub back: Option<TextureHandle>,
    pub failed: bool,
}

/// What the card is made of, which follows the player's rank.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    pub name: &'static str,
    pub color: Color32,
    /// How much light the foil gives back, and how much of it is rainbow.
    sheen: f32,
    rainbow: f32,
}

const FINISHES: [Finish; 9] = [
    finish("Iron", [0x8A, 0x90, 0x98], 0.35, 0.0),
    finish("Bronze", [0xC2, 0x8A, 0x56], 0.42, 0.0),
    finish("Silver", [0xC4, 0xCE, 0xD6], 0.5, 0.1),
    finish("Gold", [0xF0, 0xC2, 0x55], 0.6, 0.15),
    finish("Platinum", [0x54, 0xC6, 0xD6], 0.65, 0.35),
    finish("Diamond", [0xBB, 0x86, 0xFF], 0.75, 0.6),
    finish("Ascendant", [0x46, 0xD6, 0x95], 0.8, 0.65),
    finish("Immortal", [0xF0, 0x5A, 0x78], 0.88, 0.7),
    finish("Radiant", [0xFF, 0xEE, 0xA8], 1.0, 0.9),
];

const fn finish(name: &'static str, [r, g, b]: [u8; 3], sheen: f32, rainbow: f32) -> Finish {
    Finish { name, color: Color32::from_rgb(r, g, b), sheen, rainbow }
}

impl Finish {
    /// A player without a rank has a plain card.
    pub fn of(rank: &RankRef) -> Self {
        let tier = ladder(rank).map(|points| (points / TIER_POINTS) as usize);
        tier.map_or(finish("Graphite", [0x70, 0x74, 0x7A], 0.25, 0.0), |tier| FINISHES[tier.min(FINISHES.len() - 1)])
    }
}

/// The finish after this one and the RR to it. Past Immortal, RR no longer
/// says how far the next rank is.
pub fn next_finish(rank: &RankRef) -> Option<(&'static str, i32)> {
    let points = ladder(rank)?;
    let tier = (points / TIER_POINTS) as usize;
    (tier + 2 < TIERS.len()).then(|| (FINISHES[tier + 1].name, ((tier + 1) as f64 * TIER_POINTS - points) as i32))
}

/// How the card is held.
#[derive(Debug, Clone, Copy, Default)]
pub struct Hold {
    /// Around its height, in radians. Past a quarter turn the back shows.
    pub turn: f32,
    /// Leaning back or forward.
    pub lean: f32,
    /// Flat on the screen, like a picture hung askew.
    pub roll: f32,
}

impl Hold {
    fn shows_back(self) -> bool {
        self.turn.cos() < 0.0
    }

    /// Where a spot on the card, from 0 to 1 each way, ends up on screen.
    fn place(self, card: Rect, spot: Vec2) -> Pos2 {
        let flat = (spot - Vec2::splat(0.5)) * card.size();
        let (x, depth) = (flat.x * self.turn.cos(), flat.x * self.turn.sin());
        let (y, depth) =
            (flat.y * self.lean.cos() - depth * self.lean.sin(), flat.y * self.lean.sin() + depth * self.lean.cos());
        let far = card.width() * 2.8;
        let near = far / (far + depth);
        let (sin, cos) = self.roll.sin_cos();
        card.center() + vec2(x * cos - y * sin, x * sin + y * cos) * near
    }
}

/// Pulls a spot outside the rounded corners back onto them.
fn rounded(spot: Vec2) -> Vec2 {
    let round = vec2(ROUND, ROUND * SIZE.x / SIZE.y);
    let inner = spot.clamp(round, Vec2::splat(1.0) - round);
    let out = (spot - inner) / round;
    if out.x != 0.0 && out.y != 0.0 && out.length() > 1.0 { inner + out.normalized() * round } else { spot }
}

/// A steady number from 0 to 1 for each pair.
fn chance(x: u32, y: u32) -> f32 {
    let mix = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    let mix = (mix ^ (mix >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((mix ^ (mix >> 12)) & 0xFFFF) as f32 / 65_535.0
}

/// Draws the card into `card`, which has the proportions of [`SIZE`]. Nothing
/// until its picture is there.
pub fn draw(ui: &Ui, card: Rect, faces: &Faces, finish: Finish, hold: Hold) {
    let back = hold.shows_back();
    let side = if back { &faces.back } else { &faces.front };
    let Some(picture) = side else { return };
    let width = card.width();
    let under = card.center() + vec2(-hold.turn.sin() * width * 0.05, width * 0.12);
    stage::glow(ui, under, card.size() * 0.86, Color32::BLACK, 0.8);
    stage::glow(ui, card.center(), card.size() * 0.95, finish.color, 0.2);

    const ACROSS: u32 = 14;
    const DOWN: u32 = 18;
    // The picture already has its corners cut.
    let spot = |x: u32, y: u32| vec2(x as f32 / ACROSS as f32, y as f32 / DOWN as f32);
    let mut face = Mesh::with_texture(picture.id());
    for y in 0..=DOWN {
        for x in 0..=ACROSS {
            let at = spot(x, y);
            // Seen from behind, left and right change places.
            let uv = pos2(if back { 1.0 - at.x } else { at.x }, at.y);
            face.vertices.push(eframe::egui::epaint::Vertex { pos: hold.place(card, at), uv, color: Color32::WHITE });
            if x < ACROSS && y < DOWN {
                let corner = y * (ACROSS + 1) + x;
                face.add_triangle(corner, corner + 1, corner + ACROSS + 1);
                face.add_triangle(corner + 1, corner + ACROSS + 2, corner + ACROSS + 1);
            }
        }
    }
    ui.painter().add(Shape::mesh(face));
    ui.painter().add(Shape::mesh(foil(card, finish, hold)));
}

/// Cracked-ice foil: facets that each flash at their own angle, added on top
/// of the picture as light.
fn foil(card: Rect, finish: Finish, hold: Hold) -> Mesh {
    const ACROSS: u32 = 9;
    const DOWN: u32 = 11;
    let side = if hold.shows_back() { 1000 } else { 0 };
    let corner = |x: u32, y: u32| {
        // Inner corners wander, so the facets don't line up.
        let free = |at: u32, all: u32| at > 0 && at < all;
        let stray = |salt: u32| (chance(x + salt + side, y * 7 + salt) - 0.5) * 0.9;
        let x = x as f32 + if free(x, ACROSS) { stray(3) } else { 0.0 };
        let y = y as f32 + if free(y, DOWN) { stray(11) } else { 0.0 };
        rounded(vec2(x / ACROSS as f32, y / DOWN as f32))
    };
    let mut mesh = Mesh::default();
    for y in 0..DOWN {
        for x in 0..ACROSS {
            let [a, b, c, d] = [corner(x, y), corner(x + 1, y), corner(x + 1, y + 1), corner(x, y + 1)];
            // Cut either way at random.
            let halves = if chance(x, y + side) < 0.5 { [[a, b, c], [a, c, d]] } else { [[a, b, d], [b, c, d]] };
            for (half, facet) in halves.into_iter().enumerate() {
                let own = chance(x * 2 + half as u32 + side, y + 77);
                for at in facet {
                    let angle = at.x * 0.75 + at.y * 0.45 + hold.turn * 0.55 + hold.lean * 0.5;
                    let flash = (TAU * (angle + own * 0.16)).cos().max(0.0).powi(5);
                    // Words are at the bottom, where the light must not drown them.
                    let calm = 1.0 - 0.75 * ((at.y - 0.5) / 0.25).clamp(0.0, 1.0);
                    let light = finish.sheen * calm * (0.04 + 0.05 * own + 0.5 * flash);
                    let hue = Color32::from(Hsva::new((angle * 1.3 + own * 0.25).rem_euclid(1.0), 0.6, 1.0, 1.0));
                    let [r, g, b, _] = finish.color.lerp_to_gamma(hue, finish.rainbow).to_array();
                    let add = |channel: u8| (f32::from(channel) * light) as u8;
                    // No alpha: the colour is added to what is underneath.
                    let color = Color32::from_rgba_premultiplied(add(r), add(g), add(b), 0);
                    mesh.colored_vertex(hold.place(card, at), color);
                }
                let last = mesh.vertices.len() as u32;
                mesh.add_triangle(last - 3, last - 2, last - 1);
            }
        }
    }
    mesh
}

/// The largest card that fits in `room`, in its middle.
pub fn fit(room: Rect) -> Rect {
    let height = room.height().min(room.width() * SIZE.y / SIZE.x);
    Rect::from_center_size(room.center(), vec2(height * SIZE.x / SIZE.y, height))
}

/// How far turned the card is on its way to one side or the other.
pub fn turning(ui: &Ui, over: bool) -> f32 {
    let t = if stage::moving(ui) {
        ui.ctx().animate_bool_with_time(eframe::egui::Id::unique("card-side"), over, 0.55)
    } else {
        f32::from(u8::from(over))
    };
    (t * t * (3.0 - 2.0 * t)) * PI
}

/// Tilted by whoever has the pointer on it, and flat otherwise.
pub fn held(ui: &Ui, card: Rect) -> Hold {
    let over = ui.input(|i| i.pointer.latest_pos()).filter(|p| stage::moving(ui) && card.contains(*p));
    let goal = over.map_or(Vec2::ZERO, |p| (p - card.center()) / (card.size() / 2.0));
    let follow = |name: &str, goal: f32| match stage::moving(ui) {
        true => ui.ctx().animate_value_with_time(eframe::egui::Id::unique(name), goal, 0.15),
        false => 0.0,
    };
    let (x, y) = (follow("tilt-x", goal.x), follow("tilt-y", goal.y));
    Hold { turn: -x * 0.45, lean: y * 0.3, roll: 0.0 }
}

/// Rounds the picture's corners, so the card can be cut out of it.
pub fn cut_out(picture: &mut ColorImage) {
    let [width, height] = picture.resolution();
    let round = width as f32 * ROUND;
    let steps = round.ceil() as usize;
    for y in (0..steps.min(height)).chain(height.saturating_sub(steps)..height) {
        for x in (0..steps.min(width)).chain(width.saturating_sub(steps)..width) {
            let at = vec2(x as f32 + 0.5, y as f32 + 0.5);
            let inner = at.clamp(Vec2::splat(round), vec2(width as f32, height as f32) - Vec2::splat(round));
            let shown = (round - (at - inner).length() + 0.5).clamp(0.0, 1.0);
            let pixel = &mut picture.pixels_mut()[y * width + x];
            *pixel = pixel.gamma_multiply(shown);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rank(tier: &str, division: u32, rr: i32) -> RankRef {
        RankRef { tier: tier.into(), division, rr: Some(rr) }
    }

    #[test]
    fn the_finish_follows_the_rank() {
        assert_eq!(Finish::of(&rank("Diamond", 2, 74)).name, "Diamond");
        assert_eq!(Finish::of(&rank("Radiant", 0, 700)).name, "Radiant");
        assert_eq!(Finish::of(&rank("Unranked", 0, 0)).name, "Graphite");
        assert_eq!(next_finish(&rank("Diamond", 2, 74)), Some(("Ascendant", 126)));
        assert_eq!(next_finish(&rank("Ascendant", 3, 90)), Some(("Immortal", 10)));
        assert_eq!(next_finish(&rank("Immortal", 1, 20)), None);
        assert_eq!(next_finish(&rank("Unranked", 0, 0)), None);
    }

    #[test]
    fn a_card_held_flat_fills_its_place_and_a_turned_one_shows_its_back() {
        let card = Rect::from_min_size(pos2(10.0, 20.0), SIZE);
        let flat = Hold::default();
        assert!((flat.place(card, Vec2::ZERO) - card.min).length() < 0.01);
        assert!((flat.place(card, Vec2::splat(1.0)) - card.max).length() < 0.01);
        assert!(!flat.shows_back() && Hold { turn: PI, ..flat }.shows_back());
        let turned = Hold { turn: 0.5, ..flat };
        assert!(turned.place(card, vec2(1.0, 0.5)).x < card.right());
    }

    #[test]
    fn corners_are_cut_round() {
        let mut picture = ColorImage::filled([200, 250], Color32::WHITE);
        cut_out(&mut picture);
        assert_eq!(picture.pixels()[0], Color32::TRANSPARENT);
        assert_eq!(picture.pixels()[200 * 125 + 100], Color32::WHITE);
        assert_eq!(rounded(vec2(0.5, 0.0)), vec2(0.5, 0.0));
        assert!(rounded(Vec2::ZERO).x > 0.0);
    }
}
