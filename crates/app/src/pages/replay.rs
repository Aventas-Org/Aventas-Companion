//! One round played back over its map, beside everything that happened in it.

use std::sync::Arc;

use aventas_core::model::Match;
use aventas_core::plan::Spot;
use aventas_core::replay::{Happened, Moment, Seen, Tape, metres, moments};
use aventas_core::rounds::{Lobby, Round, Side};
use eframe::egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Id, Key, Layout, Modifiers, Pos2, Rect, Role, Sense, Shape,
    Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use super::lobby::who;
use crate::art::{self, Found, Plan};
use crate::state::{Action, Filming, Replay};
use crate::theme::{self, BG, CARD, EDGE, HOVER, LINE, LOSS, MUTED, PANEL, SOFT, TEXT, WIN};
use crate::widgets::{PAGE_TOP, display, focus_ring, meter, muted, primary, quiet, secondary, segmented, text};
use crate::{chrome, format};

/// How long the last moment stays before the replay stops, in milliseconds.
pub(super) const AFTER: f32 = 1_500.0;
/// How long a kill's line stays up while playing, in round time.
const LINGER: u32 = 2_500;
const SPEEDS: [(f32, &str); 3] = [(1.0, "1×"), (2.0, "2×"), (4.0, "4×")];
const ROW: f32 = 40.0;
const CLOSE: f32 = 2.4;
/// The height of everything under the map.
const CONTROLS: f32 = 140.0;

fn wanted() -> Id {
    Id::unique("show the replay")
}

/// Brings the map into view once the round that was just picked is drawn.
pub fn reveal(ui: &Ui) {
    ui.data_mut(|d| d.insert_temp(wanted(), true));
}

pub(super) fn clock(at: u32) -> String {
    format!("{}:{:02}", at / 60_000, at / 1_000 % 60)
}

pub(super) fn side_color(side: Side) -> Color32 {
    if side == Side::Ally { WIN } else { LOSS }
}

/// Teams differ in shape as well as colour: round for yours, square for theirs.
pub(super) fn corners(side: Side, size: f32) -> CornerRadius {
    CornerRadius::same(if side == Side::Ally { size / 2.0 } else { size * 0.22 } as u8)
}

pub(super) fn name(lobby: &Lobby, player: usize) -> String {
    let player = &lobby.players[player];
    if player.you { "You".into() } else { player.name.clone().unwrap_or_else(|| player.agent.clone()) }
}

/// What a screen reader hears, where colour can't tell two of one agent apart.
fn spoken(lobby: &Lobby, player: usize) -> String {
    let side = if lobby.players[player].side == Side::Ally { "your team" } else { "the other team" };
    if lobby.players[player].you { "You".into() } else { format!("{} on {side}", who(&lobby.players[player])) }
}

pub(super) struct Scene<'a> {
    lobby: &'a Lobby,
    pub round: &'a Round,
    pub all: Vec<Moment>,
    game: &'a Match,
    index: usize,
    /// Round time, and whether it is exactly one of `all`.
    pub at: u32,
    now: Option<usize>,
    pub follow: usize,
}

impl<'a> Scene<'a> {
    pub fn new(lobby: &'a Lobby, game: &'a Match, index: usize, view: &Replay, all: Vec<Moment>, at: u32) -> Self {
        let now = (!view.playing).then(|| all.iter().position(|m| m.at == at)).flatten();
        let follow = view.follow.filter(|f| *f < lobby.players.len()).unwrap_or(lobby.me());
        Self { lobby, round: &lobby.rounds[index], all, game, index, at, now, follow }
    }

    /// The latest moment at or before the time shown.
    fn latest(&self) -> Option<usize> {
        self.all.partition_point(|m| m.at <= self.at).checked_sub(1)
    }
}

pub fn replay(
    ui: &mut Ui,
    lobby: &Lobby,
    game: &Match,
    index: usize,
    (view, filming): (Replay, &Filming),
    actions: &mut Vec<Action>,
) {
    let round = &lobby.rounds[index];
    let all = moments(lobby, round);
    let (Some(first), Some(last)) = (all.first().map(|m| m.at), all.last().map(|m| m.at)) else { return };
    let end = last as f32 + AFTER;
    let mut next = view;
    if view.playing {
        let step = ui.input(|i| i.stable_dt).min(0.1) * 1_000.0 * view.speed;
        let at = view.at.unwrap_or(0.0) + step;
        next.at = Some(at.min(end));
        next.playing = at < end;
        ui.ctx().request_repaint();
    }
    let at = view.at.unwrap_or(first as f32).clamp(0.0, end) as u32;
    let scene = Scene::new(lobby, game, index, &view, all, at);
    keys(ui, &scene, &mut next);

    ui.add_space(20.0);
    let gap = 36.0;
    // Small enough that the map and its controls are on screen together.
    let room = ui.ctx().content_rect().height() - PAGE_TOP - chrome::FOOTER - CONTROLS;
    let map = ((ui.available_width() - gap) * 0.54).min(room).clamp(380.0, 760.0).floor();
    let side = (ui.available_width() - gap - map).min(640.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let column = Layout::top_down(Align::Min);
        ui.allocate_ui_with_layout(vec2(map, 0.0), column, |ui| {
            ui.set_width(map);
            ui.spacing_mut().item_spacing.x = 8.0;
            plan(ui, &scene, map, &mut next);
            ui.add_space(4.0);
            let idle = matches!(filming, Filming::Idle);
            controls(ui, &scene, end, &mut next, idle, actions);
            film(ui, filming, actions);
        });
        ui.add_space(gap);
        ui.allocate_ui_with_layout(vec2(side, 0.0), column, |ui| {
            ui.set_width(side);
            ui.spacing_mut().item_spacing.x = 8.0;
            heading(ui, &scene, actions);
            teams(ui, &scene, &mut next);
            list(ui, &scene, &mut next);
        });
    });
    ui.add_space(12.0);
    muted(
        ui,
        "Riot records where everyone stands at each kill, plant and defuse, and nothing in between. Between those \
         moments players are faded and follow the shortest way, which is our estimate. Riot doesn't record where or \
         when abilities are used, only the kills they get.",
    );
    if next != view {
        actions.push(Action::SetReplay(next));
    }
}

/// To another moment, stopping there.
fn jump(scene: &Scene, forward: bool, next: &mut Replay) {
    let at = scene.at;
    let found = if forward { scene.all.iter().find(|m| m.at > at) } else { scene.all.iter().rev().find(|m| m.at < at) };
    next.playing = false;
    next.at = Some(found.map_or(if forward { at as f32 } else { 0.0 }, |m| m.at as f32));
}

fn play(scene: &Scene, end: f32, next: &mut Replay) {
    next.playing = !next.playing;
    // Playing from the end, or from where the round opened, starts it over.
    if next.playing && next.at.is_none_or(|at| at >= end) {
        next.at = Some(0.0);
    } else if next.at.is_none() {
        next.at = Some(scene.at as f32);
    }
}

/// Space plays and the arrows step, unless something else has the keyboard.
fn keys(ui: &Ui, scene: &Scene, next: &mut Replay) {
    if ui.memory(|m| m.focused().is_some()) {
        return;
    }
    let pressed = |key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
    if pressed(Key::Space) {
        play(scene, scene.all.last().map_or(0.0, |m| m.at as f32 + AFTER), next);
    }
    if pressed(Key::ArrowRight) {
        jump(scene, true, next);
    }
    if pressed(Key::ArrowLeft) {
        jump(scene, false, next);
    }
}

type Kept = (String, usize, Arc<Tape>);

/// Finding everyone's way takes a moment, so it's done once for each round.
fn tape(ui: &Ui, scene: &Scene, plan: &Plan) -> Arc<Tape> {
    let id = Id::unique("replay tape");
    let kept = ui.data(|d| d.get_temp::<Kept>(id));
    if let Some((_, _, tape)) = kept.filter(|(game, index, _)| *game == scene.game.id && *index == scene.index) {
        return tape;
    }
    let tape = Arc::new(Tape::new(scene.lobby, scene.round, &plan.map, &plan.floor));
    ui.data_mut(|d| d.insert_temp::<Kept>(id, (scene.game.id.clone(), scene.index, tape.clone())));
    tape
}

pub(super) fn plan(ui: &mut Ui, scene: &Scene, size: f32, next: &mut Replay) {
    let (area, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.data_mut(|d| d.remove_temp::<bool>(wanted())).is_some() {
        ui.scroll_to_rect(area.with_max_y(area.bottom() + CONTROLS), None);
    }
    ui.painter().rect_filled(area, CARD, PANEL);
    let plan = match art::map_plan(ui, &scene.game.map) {
        Found::Yes(plan) => plan,
        found => {
            let words = match found {
                Found::Soon => "Loading the map",
                _ => "The map couldn't be loaded. Check your connection.",
            };
            ui.painter().text(area.center(), Align2::CENTER_CENTER, words, theme::body(14.0), MUTED);
            return;
        }
    };
    let tape = tape(ui, scene, &plan);
    let (middle, zoom) = camera(ui, scene, &tape, next.close);
    let whole = area.shrink(10.0);
    let ground = Rect::from_min_size(area.center() - middle * whole.width() * zoom, whole.size() * zoom);
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(area));
    ui.set_clip_rect(area.shrink(1.0).intersect(ui.clip_rect()));
    plan.paint(ui, ground);
    let on = |spot: Spot| ground.min + vec2(spot[0], spot[1]) * ground.size();
    let unit = size / 600.0 * (1.0 + (zoom - 1.0) * 0.25);
    let mut taken: Vec<Rect> = Vec::new();

    for (letter, middle) in &plan.sites {
        let ink = TEXT.gamma_multiply(0.38);
        ui.painter().text(on(*middle), Align2::CENTER_CENTER, letter, theme::semibold(30.0 * unit), ink);
    }
    if next.places {
        for place in plan.map.places.iter().filter(|p| !p.name.ends_with(" Site")) {
            // Names that would cover another wait for a closer look.
            let at = on(place.at);
            if area.contains(at) {
                label(ui, area, at, &place.name, (11.0, SOFT, 0.7), &mut taken, false);
            }
        }
    }

    // Since the moment before this one, or since the latest while between two.
    let before = scene.latest().map_or(0, |i| if scene.now.is_some() { i } else { i + 1 });
    let since = before.checked_sub(1).map_or(0, |i| scene.all[i].at);
    if next.ways {
        for player in (0..scene.lobby.players.len()).filter(|p| *p != scene.follow) {
            let color = side_color(scene.lobby.players[player].side).gamma_multiply(0.5);
            way(ui, &tape.trail(player, since, scene.at), &on, Stroke::new(1.5, color));
        }
    }
    way(ui, &tape.trail(scene.follow, 0, scene.at), &on, Stroke::new(2.5, TEXT.gamma_multiply(0.9)));

    if let Some(at) = tape.plant.filter(|_| scene.round.plant.as_ref().is_some_and(|p| p.at <= scene.at)) {
        let done = scene.round.defuse.as_ref().is_some_and(|d| d.at <= scene.at);
        spike(ui, on(at), 9.0 * unit, if done { MUTED } else { theme::NOTICE });
    }

    // The followed player last, so nobody covers them.
    let mut order: Vec<usize> = (0..scene.lobby.players.len()).collect();
    order.sort_by_key(|p| *p == scene.follow);
    let killing = killing(scene);
    let mut names = Vec::new();
    for player in order {
        let Some(seen) = tape.seen(player, scene.at) else { continue };
        let who = &scene.lobby.players[player];
        let color = side_color(who.side);
        let part = killing.is_some_and(|(a, b)| a == player || b == player);
        let (spot, faded) = match seen {
            Seen::Fallen(spot) => {
                let fresh = killing.is_some_and(|(_, victim)| victim == player);
                fallen(
                    ui,
                    on(spot),
                    if fresh { 9.0 } else { 6.0 } * unit,
                    color.gamma_multiply(if fresh { 1.0 } else { 0.55 }),
                );
                if fresh {
                    names.push((on(spot), 12.0 * unit, player, color));
                }
                continue;
            }
            Seen::Recorded(spot) => (spot, false),
            Seen::Guessed(spot) => (spot, true),
        };
        let followed = player == scene.follow;
        let face = if followed || part { 34.0 } else { 28.0 } * unit;
        let middle = on(spot);
        let frame = Rect::from_center_size(middle, Vec2::splat(face));
        if let Some(look) = tape.look(player, scene.at) {
            sight(ui, middle, vec2(look[0], look[1]), face, color.gamma_multiply(if faded { 0.6 } else { 1.0 }));
        }
        let round = corners(who.side, face);
        ui.painter().rect_filled(frame.expand(2.0), corners(who.side, face + 4.0), BG);
        art::agent_face(ui, frame, &who.agent, round, if faded { 0.7 } else { 1.0 });
        let ring = Stroke::new(if followed { 3.0 } else { 2.0 }, if followed { TEXT } else { color });
        ui.painter().rect_stroke(frame, round, ring, StrokeKind::Outside);
        if followed {
            // Which team they are on still shows.
            let outer = frame.expand(3.0);
            ui.painter().rect_stroke(
                outer,
                corners(who.side, face + 6.0),
                Stroke::new(1.5, color),
                StrokeKind::Outside,
            );
        }
        if followed || part {
            names.push((middle, face / 2.0 + 4.0, player, color));
        }
        let response = ui.interact(frame, ui.scope_id().with(("on the map", player)), Sense::click());
        pick(ui, scene, player, &response, next);
    }
    if let Some((killer, victim)) = killing
        && killer != victim
    {
        let place = |player| match tape.seen(player, scene.at) {
            Some(Seen::Recorded(s) | Seen::Guessed(s) | Seen::Fallen(s)) => Some(on(s)),
            None => None,
        };
        if let (Some(from), Some(to)) = (place(killer), place(victim)) {
            shot(ui, from, to, 21.0 * unit, 12.0 * unit, side_color(scene.lobby.players[killer].side));
        }
    }
    taken.clear();
    for (middle, below, player, color) in names {
        let at = middle + vec2(0.0, below + 9.0);
        label(ui, area, at, &name(scene.lobby, player), (12.5, color, 0.85), &mut taken, true);
    }
}

/// What part of the map is at the middle of the view, and how close it is.
fn camera(ui: &Ui, scene: &Scene, tape: &Tape, close: bool) -> (Vec2, f32) {
    let place = |player| match tape.seen(player, scene.at)? {
        Seen::Recorded(s) | Seen::Guessed(s) | Seen::Fallen(s) => Some(vec2(s[0], s[1])),
    };
    let pair = killing(scene).unwrap_or((scene.follow, scene.follow));
    let target = match (place(pair.0), place(pair.1)) {
        (Some(a), Some(b)) if close => (a + b) / 2.0,
        _ => Vec2::splat(0.5),
    };
    let id = ui.scope_id().with("camera");
    let toward = |part: &str, value: f32| ui.ctx().animate_value_with_time(id.with(part), value, 0.35);
    let zoom = toward("zoom", if close { CLOSE } else { 1.0 });
    // Never past the edge of the map.
    let edge = 0.5 / zoom;
    let held = |v: f32| v.clamp(edge, 1.0 - edge);
    (vec2(held(toward("x", held(target.x))), held(toward("y", held(target.y)))), zoom)
}

/// Who is killing whom right now.
fn killing(scene: &Scene) -> Option<(usize, usize)> {
    let moment = scene.all[scene.latest()?];
    let Happened::Kill(kill) = moment.what else { return None };
    let kill = &scene.round.kills[kill];
    (scene.at - moment.at <= LINGER).then_some((kill.killer, kill.victim))
}

/// Words on the map, over their own ground and never past its edge.
/// One that would cover another moves below it, or stays away unless it `must`.
pub(super) fn label(
    ui: &Ui,
    area: Rect,
    at: Pos2,
    words: &str,
    (size, color, ground): (f32, Color32, f32),
    taken: &mut Vec<Rect>,
    must: bool,
) {
    let galley = ui.painter().layout_no_wrap(words.to_owned(), theme::medium(size), color);
    let mut back = Rect::from_center_size(at, galley.size() + vec2(10.0, 4.0));
    let inside = area.shrink(4.0);
    back = back.translate(vec2(
        (inside.left() - back.left()).max(0.0) + (inside.right() - back.right()).min(0.0),
        (inside.top() - back.top()).max(0.0) + (inside.bottom() - back.bottom()).min(0.0),
    ));
    while let Some(other) = taken.iter().find(|t| t.intersects(back)) {
        if !must || other.bottom() > area.bottom() {
            return;
        }
        back = back.translate(vec2(0.0, other.bottom() + 1.0 - back.top()));
    }
    taken.push(back);
    ui.painter().rect_filled(back, 5, BG.gamma_multiply(ground));
    ui.painter().galley(back.min + vec2(5.0, 2.0), galley, color);
}

/// Dashed, because it is worked out and not recorded.
fn way(ui: &Ui, spots: &[Spot], on: &impl Fn(Spot) -> Pos2, stroke: Stroke) {
    let points: Vec<Pos2> = spots.iter().map(|s| on(*s)).collect();
    if points.len() > 1 {
        ui.painter().extend(Shape::dashed_line(&points, stroke, 6.0, 5.0));
    }
}

pub(super) fn fallen(ui: &Ui, at: Pos2, arm: f32, color: Color32) {
    for (dark, stroke) in [(true, Stroke::new(5.0, BG)), (false, Stroke::new(2.5, color))] {
        let arm = if dark { arm + 1.0 } else { arm };
        ui.painter().line_segment([at - Vec2::splat(arm), at + Vec2::splat(arm)], stroke);
        ui.painter().line_segment([at - vec2(arm, -arm), at + vec2(arm, -arm)], stroke);
    }
}

fn spike(ui: &Ui, at: Pos2, arm: f32, color: Color32) {
    let points = [vec2(0.0, -arm), vec2(arm, 0.0), vec2(0.0, arm), vec2(-arm, 0.0)].map(|v| at + v).to_vec();
    ui.painter().add(Shape::convex_polygon(points, color, Stroke::new(2.0, BG)));
}

/// A short beam from a portrait to where the player was looking.
fn sight(ui: &Ui, from: Pos2, look: Vec2, face: f32, color: Color32) {
    let (reach, half) = (face * 0.5 + 9.0, 0.42_f32);
    let turned = |angle: f32| {
        let (sin, cos) = angle.sin_cos();
        vec2(look.x * cos - look.y * sin, look.x * sin + look.y * cos)
    };
    let base = face * 0.5 + 1.0;
    let points = vec![from + turned(-half) * base, from + look * reach, from + turned(half) * base];
    ui.painter().add(Shape::convex_polygon(points, color, Stroke::NONE));
}

fn shot(ui: &Ui, from: Pos2, to: Pos2, start: f32, stop: f32, color: Color32) {
    let along = (to - from).normalized();
    let (from, to) = (from + along * start, to - along * stop);
    if (to - from).dot(along) < 8.0 {
        return;
    }
    let side = vec2(-along.y, along.x) * 5.0;
    ui.painter().line_segment([from, to], Stroke::new(5.0, BG.gamma_multiply(0.8)));
    ui.painter().line_segment([from, to - along * 7.0], Stroke::new(2.5, color));
    let head = vec![to, to - along * 10.0 + side, to - along * 10.0 - side];
    ui.painter().add(Shape::convex_polygon(head, color, Stroke::NONE));
}

/// Choosing a player follows them; choosing them again goes back to the member.
fn pick(ui: &Ui, scene: &Scene, player: usize, response: &eframe::egui::Response, next: &mut Replay) {
    let words = format!("Follow {}", spoken(scene.lobby, player));
    let on = scene.follow == player;
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &words));
    focus_ring(ui, response);
    if response.clicked() {
        next.follow = if on { None } else { Some(player) };
    }
    response.clone().on_hover_cursor(CursorIcon::PointingHand).on_hover_text(who(&scene.lobby.players[player]));
}

fn controls(ui: &mut Ui, scene: &Scene, end: f32, next: &mut Replay, idle: bool, actions: &mut Vec<Action>) {
    let playing = next.playing;
    track(ui, scene, end, next);
    ui.horizontal(|ui| {
        if primary(ui, if playing { "Pause" } else { "Play" }).on_hover_text("Space").clicked() {
            play(scene, end, next);
        }
        if secondary(ui, "Previous").on_hover_text("Left arrow").clicked() {
            jump(scene, false, next);
        }
        if secondary(ui, "Next").on_hover_text("Right arrow").clicked() {
            jump(scene, true, next);
        }
        ui.add_space(8.0);
        if let Some(speed) = segmented(ui, next.speed, &SPEEDS) {
            next.speed = speed;
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 20.0;
        if quiet(ui, if next.close { "Show the whole map" } else { "Zoom in" }).clicked() {
            next.close = !next.close;
        }
        if quiet(ui, if next.ways { "Hide routes" } else { "Show routes" }).clicked() {
            next.ways = !next.ways;
        }
        if quiet(ui, if next.places { "Hide place names" } else { "Show place names" }).clicked() {
            next.places = !next.places;
        }
        if idle && quiet(ui, "Save as video").clicked() {
            actions.push(Action::SaveFilm);
        }
    });
}

/// Making a video of the round, from asking for it to finding the file.
fn film(ui: &mut Ui, filming: &Filming, actions: &mut Vec<Action>) {
    if matches!(filming, Filming::Idle) {
        return;
    }
    ui.add_space(6.0);
    let again = |ui: &mut Ui, label: &str, actions: &mut Vec<Action>| {
        if quiet(ui, label).clicked() {
            actions.push(Action::SaveFilm);
        }
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        match filming {
            Filming::Idle => {}
            Filming::Making { part, .. } => {
                let words = format!("Making your video, {:.0}%", part * 100.0);
                ui.label(text(words, theme::body(14.0), SOFT));
                meter(ui, 120.0, f64::from(*part) * 100.0, TEXT);
                if quiet(ui, "Stop").clicked() {
                    actions.push(Action::StopFilm);
                }
            }
            Filming::Saved(path) => {
                ui.label(text("Saved to your Videos folder.", theme::body(14.0), SOFT));
                if quiet(ui, "Show it").clicked() {
                    actions.push(Action::ShowFile(path.clone()));
                }
                again(ui, "Save another", actions);
            }
            Filming::Failed(error) => {
                ui.vertical(|ui| {
                    ui.label(text(error.to_string(), theme::body(14.0), theme::NOTICE));
                    again(ui, "Try again", actions);
                });
            }
        }
    });
}

/// The round as a line to drag along, marked wherever something happened.
fn track(ui: &mut Ui, scene: &Scene, end: f32, next: &mut Replay) {
    let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click_and_drag());
    let clock_width = 40.0;
    let y = area.center().y;
    let line = Rect::from_min_max(pos2(area.left() + clock_width, y - 2.0), pos2(area.right() - 6.0, y + 2.0));
    let along = |at: f32| line.left() + line.width() * (at / end).clamp(0.0, 1.0);
    let painter = ui.painter();
    painter.text(pos2(area.left(), y), Align2::LEFT_CENTER, clock(scene.at), theme::number(13.0), TEXT);
    painter.rect_filled(line, 2, LINE);
    painter.rect_filled(line.with_max_x(along(scene.at as f32)), 2, EDGE);
    for moment in &scene.all {
        let x = along(moment.at as f32);
        match moment.what {
            Happened::Kill(kill) => {
                let ours = scene.lobby.side(scene.round.kills[kill].killer) == Some(Side::Ally);
                // Up for your team and down for theirs, as in the rounds above.
                let (top, bottom) = if ours { (y - 12.0, y) } else { (y, y + 12.0) };
                let mark = Rect::from_min_max(pos2(x - 1.5, top), pos2(x + 1.5, bottom));
                painter.rect_filled(mark, 1, if ours { WIN } else { LOSS });
            }
            Happened::Plant => spike(ui, pos2(x, y), 6.0, theme::NOTICE),
            Happened::Defuse => spike(ui, pos2(x, y), 6.0, MUTED),
        }
    }
    let knob = pos2(along(scene.at as f32), y);
    painter.circle(knob, 6.0, TEXT, Stroke::new(2.0, BG));
    let words = format!("Round time {}", clock(scene.at));
    response.widget_info(|| WidgetInfo::slider(true, f64::from(scene.at) / 1_000.0, &words));
    focus_ring(ui, &response);
    if let Some(pointer) = response.interact_pointer_pos().filter(|_| response.clicked() || response.dragged()) {
        let part = ((pointer.x - line.left()) / line.width()).clamp(0.0, 1.0);
        let at = part * end;
        // Close to a mark means that mark.
        let near = |m: &&Moment| (along(m.at as f32) - pointer.x).abs() < 5.0;
        next.at = Some(scene.all.iter().find(near).map_or(at, |m| m.at as f32));
        next.playing = false;
    }
    response.on_hover_cursor(CursorIcon::PointingHand);
}

fn heading(ui: &mut Ui, scene: &Scene, actions: &mut Vec<Action>) {
    let (round, index) = (scene.round, scene.index);
    let before = &scene.lobby.rounds[..=index];
    let won = before.iter().filter(|r| r.won).count();
    let narrow = ui.available_width() < 440.0;
    let mut rounds = |ui: &mut Ui, backwards: bool| {
        ui.spacing_mut().item_spacing.x = 16.0;
        let last = scene.lobby.rounds.len() - 1;
        let mut ways = [("Previous round", index.checked_sub(1)), ("Next round", (index < last).then_some(index + 1))];
        if backwards {
            ways.reverse();
        }
        for (label, to) in ways {
            if let Some(to) = to
                && quiet(ui, label).clicked()
            {
                actions.push(Action::ShowRound(to));
            }
        }
    };
    ui.horizontal(|ui| {
        ui.label(display(format!("Round {}", index + 1), 32.0));
        ui.add_space(6.0);
        let (word, color) = if round.won { ("Won", WIN) } else { ("Lost", LOSS) };
        ui.label(display(word, 32.0).color(color));
        if !narrow {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| rounds(ui, true));
        }
    });
    if narrow {
        ui.horizontal(|ui| rounds(ui, false));
    }
    let half = if round.attacking { "Attacking" } else { "Defending" };
    let line = format!("{half}, decided by {}. {won}\u{2013}{} after it.", round.outcome.words(), before.len() - won);
    ui.label(text(line, theme::body(14.0), SOFT));

    let mine = scene.lobby.mine(round);
    let kills = if mine.kills == 1 { "1 kill".into() } else { format!("{} kills", mine.kills) };
    let mut line = format!("You got {kills} and {}", if mine.died { "died" } else { "survived" });
    if let Some(spent) = round.spent {
        line += &format!(", after spending {} credits", format::grouped(spent));
    }
    ui.label(text(format!("{line}."), theme::body(14.0), SOFT));
    if let Some(clutch) = mine.clutch {
        let result = if clutch.won { "won" } else { "lost" };
        ui.label(text(format!("You {result} a 1v{}.", clutch.enemies), theme::medium(14.0), TEXT));
    }
    ui.add_space(14.0);
}

/// Who is still up on each side. Pick anyone to follow them.
fn teams(ui: &mut Ui, scene: &Scene, next: &mut Replay) {
    let latest = scene.latest();
    let width = ui.available_width() / 2.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for side in [Side::Ally, Side::Enemy] {
            ui.vertical(|ui| {
                ui.set_width(width);
                let team: Vec<usize> =
                    (0..scene.lobby.players.len()).filter(|p| scene.lobby.side(*p) == Some(side)).collect();
                let alive = latest.map_or(team.len(), |i| scene.all[i].alive[usize::from(side == Side::Enemy)]);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let slot = ((width - 14.0) / team.len().max(1) as f32 - 6.0).min(34.0);
                    for &player in &team {
                        let (slot, response) = ui.allocate_exact_size(Vec2::splat(slot), Sense::click());
                        let face = slot.shrink(3.0);
                        let round = corners(side, face.width());
                        let up = !dead(scene, player);
                        art::agent_face(
                            ui,
                            face,
                            &scene.lobby.players[player].agent,
                            round,
                            if up { 1.0 } else { 0.25 },
                        );
                        let color = if player == scene.follow { TEXT } else { side_color(side) };
                        let color = if up { color } else { EDGE };
                        ui.painter().rect_stroke(face, round, Stroke::new(2.0, color), StrokeKind::Outside);
                        if !up {
                            fallen(ui, face.center(), 6.0, MUTED);
                        }
                        pick(ui, scene, player, &response, next);
                    }
                });
                let words = if side == Side::Ally { "Your team" } else { "Other team" };
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(text(format!("{words}, {alive} alive"), theme::medium(13.0), SOFT));
                if let Some(worth) = worth(scene, &team) {
                    let line = format!("About {} credits each", format::grouped(worth));
                    ui.label(text(line, theme::body(13.0), MUTED)).on_hover_text("What their weapons and shields cost");
                }
            });
        }
    });
    ui.add_space(6.0);
    let line = if scene.follow == scene.lobby.me() {
        "Your route is the white dashed line. Pick a portrait to follow someone else.".to_owned()
    } else {
        format!("Following {}. Pick them again to go back to you.", spoken(scene.lobby, scene.follow))
    };
    ui.label(text(line, theme::body(13.0), MUTED));
    ui.add_space(10.0);
}

fn worth(scene: &Scene, team: &[usize]) -> Option<u32> {
    let all: Option<Vec<u32>> = team.iter().map(|p| scene.round.loadouts.get(*p).copied()).collect();
    let all = all.filter(|a| !a.is_empty())?;
    Some(all.iter().sum::<u32>() / all.len() as u32 / 50 * 50)
}

pub(super) fn dead(scene: &Scene, player: usize) -> bool {
    let past = scene.all.iter().filter(|m| m.at <= scene.at);
    past.fold(false, |down, moment| {
        let up = aventas_core::replay::stands(scene.round, moment.what).iter().any(|s| s.player == player);
        let killed = matches!(moment.what, Happened::Kill(k) if scene.round.kills[k].victim == player);
        killed || (down && !up)
    })
}

/// Everything that happened, each a way to that moment.
fn list(ui: &mut Ui, scene: &Scene, next: &mut Replay) {
    let plan = match art::map_plan(ui, &scene.game.map) {
        Found::Yes(plan) => Some(plan),
        _ => None,
    };
    let latest = scene.latest();
    ui.spacing_mut().item_spacing.y = 2.0;
    for (order, moment) in scene.all.iter().enumerate() {
        let on = latest == Some(order);
        let (row, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), ROW + 14.0 * f32::from(u8::from(on))), Sense::click());
        if on || response.hovered() {
            ui.painter().rect_filled(row, theme::RADIUS, if on { HOVER } else { PANEL });
        }
        let y = row.top() + ROW / 2.0;
        let ahead = moment.at > scene.at;
        let dim = |color: Color32| if ahead { color.gamma_multiply(0.85) } else { color };
        let write = |x: f32, align: Align2, words: &str, font, color| {
            ui.painter().text(pos2(x, y), align, words, font, dim(color));
        };
        write(row.left() + 12.0, Align2::LEFT_CENTER, &clock(moment.at), theme::number(13.0), MUTED);
        let count = format!("{} v {}", moment.alive[0], moment.alive[1]);
        write(row.right() - 12.0, Align2::RIGHT_CENTER, &count, theme::number(13.0), SOFT);
        let person = |x: f32, player: usize| {
            let who = &scene.lobby.players[player];
            let face = Rect::from_center_size(pos2(x + 13.0, y), Vec2::splat(26.0));
            art::agent_face(ui, face, &who.agent, corners(who.side, 26.0), if ahead { 0.75 } else { 1.0 });
            let font = if who.you { theme::semibold(14.0) } else { theme::medium(14.0) };
            write(x + 34.0, Align2::LEFT_CENTER, &name(scene.lobby, player), font, side_color(who.side));
        };
        let from = row.left() + 56.0;
        let span = row.width() - 56.0 - 60.0;
        let place = |at: Option<aventas_core::rounds::Point>| {
            let (plan, at) = (plan.as_ref()?, at?);
            plan.map.nearest(plan.map.locate(at.x, at.y)).map(str::to_owned)
        };
        let (words, more) = match moment.what {
            Happened::Kill(k) => {
                let kill = &scene.round.kills[k];
                person(from, kill.killer);
                let icon = Rect::from_center_size(pos2(from + span * 0.5, y), vec2(64.0, 20.0));
                if !art::kill_icon(ui, icon, &scene.lobby.players[kill.killer].agent, &kill.weapon) {
                    write(icon.center().x, Align2::CENTER_CENTER, &kill.weapon, theme::body(13.0), SOFT);
                }
                person(from + span * 0.65, kill.victim);
                let (a, b) = (spoken(scene.lobby, kill.killer), spoken(scene.lobby, kill.victim));
                let mut more = vec![kill.weapon.clone()];
                more.extend(metres(scene.round, k).map(|m| format!("{m} m")));
                more.extend(place(kill.fell).map(|p| format!("at {p}")));
                (format!("{a} killed {b}"), more.join(", "))
            }
            what => {
                let (spike, verb) = if what == Happened::Plant {
                    (scene.round.plant.as_ref(), "planted the spike")
                } else {
                    (scene.round.defuse.as_ref(), "defused the spike")
                };
                let Some(spike) = spike else { continue };
                person(from, spike.player);
                write(from + span * 0.5 - 32.0, Align2::LEFT_CENTER, verb, theme::body(14.0), TEXT);
                let more = place(spike.place).map(|p| format!("Near {p}")).unwrap_or_default();
                (format!("{} {verb}", spoken(scene.lobby, spike.player)), more)
            }
        };
        if on {
            let at = pos2(from + 34.0, row.bottom() - 11.0);
            ui.painter().text(at, Align2::LEFT_CENTER, &more, theme::body(13.0), SOFT);
        }
        let words = format!("{}, {words}, {more}, {count}", clock(moment.at));
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &words));
        focus_ring(ui, &response);
        if response.clicked() {
            next.at = Some(moment.at as f32);
            next.playing = false;
        }
        response.on_hover_cursor(CursorIcon::PointingHand);
    }
}
