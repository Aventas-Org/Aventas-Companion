//! Light, depth and drift behind the player's agent. It all holds still when
//! Windows animations are off, and while VALORANT is running, so the app never
//! takes frames from the game.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use eframe::egui::{Color32, Context, Id, Mesh, Pos2, Rect, Shape, Ui, Vec2, pos2, vec2};

/// How often drifting things move.
const FRAME: Duration = Duration::from_millis(33);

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

/// Whether things may move at all.
pub fn moving(ui: &Ui) -> bool {
    let playing = ui.data(|data| data.get_temp::<Playing>(Id::NULL)).is_some_and(|p| p.0);
    ui.style().animation_time > 0.0 && !playing
}

/// Whether someone is looking, so that things may drift on their own.
pub fn watched(ui: &Ui) -> bool {
    moving(ui) && ui.input(|i| i.focused && i.pointer.has_pointer())
}

/// Asks for the next step of a drift.
pub fn drift(ui: &Ui) {
    ui.ctx().request_repaint_after(FRAME);
}

/// Where the pointer is, from -1 to 1 each way, followed at a distance. Things
/// that shift with it seem to stand at different depths.
pub fn sway(ui: &Ui) -> Vec2 {
    if !moving(ui) {
        return Vec2::ZERO;
    }
    let window = ui.ctx().content_rect();
    let (now, pointer) = ui.input(|i| (i.time, i.pointer.latest_pos().filter(|p| window.contains(*p))));
    let goal = pointer.map_or(Vec2::ZERO, |p| (p - window.center()) / (window.size() / 2.0));
    let id = Id::unique("sway");
    let (value, seen) = ui.data(|data| data.get_temp::<(Vec2, f64)>(id)).unwrap_or((Vec2::ZERO, now));
    let pace = 1.0 - (-((now - seen) as f32).clamp(0.0, 0.1) * 5.0).exp();
    let value = value + (goal - value) * pace;
    ui.data_mut(|data| data.insert_temp(id, (value, now)));
    if (goal - value).length() > 0.004 {
        ui.ctx().request_repaint();
    }
    value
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

/// Dust in the light, rising slowly. Only there while someone is looking.
pub fn motes(ui: &Ui, area: Rect, color: Color32) {
    if !watched(ui) {
        return;
    }
    let time = ui.input(|i| i.time);
    for index in 0..34_u32 {
        // Spread by the golden ratio, so no two start alike and none line up.
        let place = |salt: f64| (f64::from(index) * 0.618_034 + salt * f64::from(index * index) * 0.013).fract();
        let life = (place(0.7) + time * (0.02 + 0.03 * place(0.3))).fract() as f32;
        let wander = ((time * 0.4 + f64::from(index)).sin() * 0.012) as f32;
        let spot =
            pos2(area.left() + area.width() * (place(1.0) as f32 + wander), area.bottom() - area.height() * life);
        let bright = (life * PI).sin() * (0.25 + 0.5 * place(0.5) as f32);
        ui.painter().circle_filled(spot, 0.8 + 1.4 * place(0.9) as f32, color.gamma_multiply(bright));
    }
    drift(ui);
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
