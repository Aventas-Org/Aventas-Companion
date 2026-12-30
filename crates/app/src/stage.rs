//! The light behind the player's agent. Nothing here follows the pointer, and
//! entrances are skipped when Windows animations are off or VALORANT is
//! running, so the app never takes frames from the game.

use std::f32::consts::TAU;

use eframe::egui::{Color32, Context, Id, Mesh, Pos2, Shape, Ui, Vec2, vec2};

#[derive(Clone, Copy)]
struct Playing(bool);

/// Tells the stage whether the game is on.
pub fn set_playing(ctx: &Context, playing: bool) {
    ctx.data_mut(|data| data.insert_temp(Id::NULL, Playing(playing)));
}

#[derive(Clone, Copy)]
struct Light(Color32);

/// Remembers the colour a page is lit in, for the frame around it.
pub fn set_light(ui: &Ui, color: Color32) {
    ui.data_mut(|data| data.insert_temp(Id::NULL, Light(color)));
}

/// The colour the open page is lit in.
pub fn light(ui: &Ui) -> Color32 {
    ui.data(|data| data.get_temp::<Light>(Id::NULL)).map_or(Color32::WHITE, |light| light.0)
}

#[derive(Clone, Copy)]
struct Top(f32);

/// Remembers where the open page starts, which scrolls with it.
pub fn set_top(ui: &Ui, top: f32) {
    ui.data_mut(|data| data.insert_temp(Id::NULL, Top(top)));
}

/// The top of the open page, behind the menu, for scenery that starts there.
pub fn top(ui: &Ui) -> f32 {
    ui.data(|data| data.get_temp::<Top>(Id::NULL)).map_or(0.0, |top| top.0)
}

/// Whether things may move at all.
pub fn moving(ui: &Ui) -> bool {
    let playing = ui.data(|data| data.get_temp::<Playing>(Id::NULL)).is_some_and(|p| p.0);
    ui.style().animation_time > 0.0 && !playing
}

/// A soft pool of light.
pub fn glow(ui: &Ui, center: Pos2, reach: Vec2, color: Color32, strength: f32) {
    const RINGS: u32 = 16;
    const SPOKES: u32 = 48;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color.gamma_multiply(strength));
    for ring in 1..=RINGS {
        let t = ring as f32 / RINGS as f32;
        let fade = color.gamma_multiply(strength * (1.0 - t * t).powi(2));
        for spoke in 0..SPOKES {
            let turn = TAU * spoke as f32 / SPOKES as f32;
            mesh.colored_vertex(center + vec2(turn.cos(), turn.sin()) * reach * t, fade);
            let next = (spoke + 1) % SPOKES;
            let (a, b) = (1 + (ring - 1) * SPOKES + spoke, 1 + (ring - 1) * SPOKES + next);
            if ring == 1 {
                mesh.add_triangle(0, a, b);
            } else {
                mesh.add_triangle(a - SPOKES, a, b);
                mesh.add_triangle(a - SPOKES, b, b - SPOKES);
            }
        }
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// How far along something is that starts `from` seconds in and takes `takes`,
/// quick at first and then settling.
pub fn ease(seconds: f32, from: f32, takes: f32) -> f32 {
    let t = ((seconds - from) / takes).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eases_from_nothing_to_all_of_it() {
        assert_eq!((ease(0.0, 0.5, 1.0), ease(0.5, 0.5, 1.0), ease(9.0, 0.5, 1.0)), (0.0, 0.0, 1.0));
        assert!(ease(0.7, 0.5, 1.0) > 0.2, "it sets off quickly");
    }
}
