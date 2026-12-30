//! What the player's matches add up to, one full-window scene at a time.

use aventas_core::model::MatchResult;
use aventas_core::rank;
use aventas_core::story::{Climb, LEAST, Story};
use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Key, Pos2, Rect, Role, Sense, Stroke, Ui, UiBuilder, Vec2, WidgetInfo, lerp,
    pos2, vec2,
};

use super::card::held_card;
use crate::foil::{self, Finish};
use crate::share::{Face, Subject};
use crate::stage::{self, ease};
use crate::state::{Action, Data, Page, Telling, View};
use crate::theme::{self, BG, EDGE, LOSS, SOFT, TEXT, WIN};
use crate::widgets::{failure, message, paint_fitted, primary, quiet, result_color, secondary, skeleton};
use crate::{art, format};

/// How long a scene stays before the next one follows.
const STAY: f32 = 7.0;
/// Scenes start by coming out of the dark.
const FADE: f32 = 0.35;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scene {
    Matches,
    Agent,
    Map,
    Climb,
    Best,
    Run,
    Card,
}

fn scenes(story: &Story) -> Vec<Scene> {
    let climb = story.climb.as_ref().map(|_| Scene::Climb);
    let run = story.run.as_ref().map(|_| Scene::Run);
    let opening = [Scene::Matches, Scene::Agent, Scene::Map].map(Some);
    opening.into_iter().chain([climb, Some(Scene::Best), run, Some(Scene::Card)]).flatten().collect()
}

/// A window to draw a scene in: sizes are given for 1240 by 800.
struct Screen<'a> {
    ui: &'a Ui,
    room: Rect,
    unit: f32,
    /// Seconds into the scene.
    at: f32,
}

impl Screen<'_> {
    fn pad(&self) -> f32 {
        64.0 * self.unit
    }

    /// Big type that rises into place `from` seconds in.
    fn poster(&self, spot: Pos2, align: Align2, words: &str, size: f32, color: Color32, from: f32) -> Rect {
        let shown = ease(self.at, from, 0.7);
        let spot = spot + vec2(0.0, (1.0 - shown) * 34.0 * self.unit);
        let room = self.room.width() - self.pad() * 2.0;
        paint_fitted(self.ui, spot, align, words, size * self.unit, room, color.gamma_multiply(shown))
    }

    fn words(&self, spot: Pos2, align: Align2, words: &str, font: FontId, color: Color32, from: f32) -> Rect {
        let shown = ease(self.at, from, 0.7);
        let spot = spot + vec2(0.0, (1.0 - shown) * 16.0 * self.unit);
        let font = FontId { size: (font.size * self.unit).max(14.0), ..font };
        self.ui.painter().text(spot, align, words, font, color.gamma_multiply(shown))
    }

    /// The map, slowly coming closer, under a wash of dark.
    fn wall(&self, map: &str, dark: f32) {
        let closer = 1.03 + 0.05 * (self.at / STAY).min(1.4);
        let sway = stage::sway(self.ui) * -8.0;
        art::map_splash(self.ui, self.room.scale_from_center(closer).translate(sway), map, CornerRadius::ZERO);
        self.ui.painter().rect_filled(self.room, 0, BG.gamma_multiply(dark));
    }

    fn floor(&self, from: f32) {
        let top = lerp(self.room.y_range(), from);
        art::wash_down(self.ui, self.room.with_min_y(top), Color32::TRANSPARENT, BG.gamma_multiply(0.96));
    }

    /// The agent in their own light, with their name behind them.
    fn agent(&self, name: &str, middle: f32, height: f32, behind: bool) {
        let light = art::agent_light(self.ui, name);
        let sway = stage::sway(self.ui);
        let shown = ease(self.at, 0.1, 0.9);
        let spot = pos2(lerp(self.room.x_range(), middle), self.room.top() + self.room.height() * 0.46);
        let reach = vec2(640.0, 620.0) * self.unit * (0.7 + 0.3 * shown);
        stage::glow(self.ui, spot + sway * -12.0, reach, light, 0.62 * shown);
        if behind {
            let word = name.to_uppercase();
            let size = 440.0 * self.unit;
            let slide = (1.0 - shown) * 90.0 * self.unit;
            let at = pos2(self.room.center().x - slide, self.room.top() + self.room.height() * 0.42);
            let room = self.room.width() - self.pad();
            paint_fitted(
                self.ui,
                at + sway * -14.0,
                Align2::CENTER_CENTER,
                &word,
                size,
                room,
                light.gamma_multiply(shown),
            );
        }
        stage::motes(self.ui, self.room, light);
        let top = self.room.top() + 56.0 * self.unit + (1.0 - shown) * 50.0 * self.unit;
        let spot = spot.x + sway.x * 12.0;
        art::agent_figure(self.ui, self.room, name, spot, top, height * self.unit, shown);
    }
}

pub fn story(ui: &mut Ui, data: &Data, view: &View, actions: &mut Vec<Action>) {
    let Some(list) = &data.matches.data else {
        match &data.matches.error {
            Some(error) => failure(ui, error, actions),
            None => skeleton(ui),
        }
        return;
    };
    let history = data.progress.data.as_ref().map(|p| p.rank_history.as_slice()).unwrap_or_default();
    let Some(story) = Story::of(&list.items, list.total, history) else {
        let left = LEAST - list.items.len();
        let words =
            format!("Play {left} more {} and your story will be ready.", if left == 1 { "match" } else { "matches" });
        message(ui, "Your story starts soon", &words, |ui| {
            if primary(ui, "Back to Overview").clicked() {
                actions.push(Action::Go(Page::Overview));
            }
        });
        return;
    };
    let scenes = scenes(&story);
    let telling = view.telling;
    let scene = telling.scene.min(scenes.len() - 1);
    let last = scene + 1 == scenes.len();
    // Without animations there is nothing to wait for, and nothing moves on.
    let moving = stage::moving(ui);
    let room = ui.max_rect();
    let at = if moving { telling.seconds } else { STAY };
    let screen = Screen { ui, room, unit: (room.width() / 1240.0).min(room.height() / 800.0).max(0.6), at };

    let spoken = match scenes[scene] {
        Scene::Matches => matches(&screen, &story),
        Scene::Agent => agent(&screen, &story),
        Scene::Map => map(&screen, &story),
        Scene::Climb => story.climb.as_ref().map(|c| climb(&screen, &story, c)).unwrap_or_default(),
        Scene::Best => best(&screen, &story),
        Scene::Run => run(&screen, &story),
        Scene::Card => String::new(),
    };
    // Pressing the picture moves on; pressing its left edge goes back.
    let whole = ui.interact(room, ui.scope_id().with("scene"), Sense::click());
    whole.widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    let pressed = whole.interact_pointer_pos().filter(|_| whole.clicked());
    match scenes[scene] {
        Scene::Best => {
            let place = Rect::from_min_size(pos2(room.left() + screen.pad(), room.bottom() - 96.0), vec2(220.0, 40.0));
            if secondary(&mut ui.new_child(UiBuilder::new().max_rect(place)), "Open this match").clicked() {
                actions.push(Action::Go(Page::Match(story.best.id.clone())));
            }
        }
        Scene::Card => finale(ui, data, view, at, actions),
        _ => {}
    }
    bars(ui, room, scene, scenes.len(), if last { 1.0 } else { at / STAY });
    let ui = &*ui;
    if moving && telling.seconds < FADE {
        ui.painter().rect_filled(room, 0, BG.gamma_multiply(1.0 - telling.seconds / FADE));
    }

    let (left, right, space) = ui.input(|i| {
        let key = |k| i.key_pressed(k);
        (key(Key::ArrowLeft), key(Key::ArrowRight), key(Key::Space))
    });
    let back = left || pressed.is_some_and(|p| p.x < room.left() + room.width() * 0.25);
    let on = right || (pressed.is_some() && !back);
    let step = ui.input(|i| i.stable_dt).min(0.1);
    let mut next = Telling { scene, ..telling };
    if back {
        next = Telling { scene: scene.saturating_sub(1), seconds: 0.0, ..telling };
    } else if on && !last {
        next = Telling { scene: scene + 1, seconds: 0.0, ..telling };
    } else if space && ui.memory(|m| m.focused().is_none()) {
        next.paused = !next.paused;
    } else if moving && !telling.paused && (!last || telling.seconds < STAY) {
        next.seconds += step;
        if next.seconds >= STAY && !last {
            next = Telling { scene: scene + 1, seconds: 0.0, ..telling };
        }
        ui.ctx().request_repaint();
    }
    if next != telling {
        actions.push(Action::Tell(next));
    }
}

/// How far the story has got.
fn bars(ui: &Ui, room: Rect, scene: usize, count: usize, along: f32) {
    let line = Rect::from_min_max(
        pos2(room.left() + 40.0, room.bottom() - 25.0),
        pos2(room.right() - 40.0, room.bottom() - 22.0),
    );
    let width = (line.width() + 6.0) / count as f32;
    for index in 0..count {
        let bar = Rect::from_min_size(pos2(line.left() + width * index as f32, line.top()), vec2(width - 6.0, 3.0));
        ui.painter().rect_filled(bar, 2, Color32::from_white_alpha(52));
        let filled = if index < scene {
            1.0
        } else if index == scene {
            along.clamp(0.0, 1.0)
        } else {
            0.0
        };
        ui.painter().rect_filled(bar.with_max_x(bar.left() + bar.width() * filled), 2, TEXT);
    }
}

fn matches(s: &Screen, story: &Story) -> String {
    let (room, unit) = (s.room, s.unit);
    s.wall(&story.map.name, 0.84);
    let light = art::agent_light(s.ui, &story.agent.name);
    stage::glow(s.ui, room.center_bottom(), vec2(room.width() * 0.6, room.height() * 0.7), light, 0.34);
    let count = story.bars.len();
    let counted = (count as f32 * ease(s.at, 0.2, 1.4)).round() as usize;
    let top = room.top() + 92.0 * unit;
    let left = room.left() + s.pad();
    let opening = if story.partial { "Your last" } else { "So far you've played" };
    s.words(pos2(left, top), Align2::LEFT_TOP, opening, theme::medium(24.0), TEXT, 0.0);
    let big = s.poster(pos2(left, top + 24.0 * unit), Align2::LEFT_TOP, &counted.to_string(), 250.0, TEXT, 0.1);
    s.poster(big.right_bottom() + vec2(18.0, -38.0) * unit, Align2::LEFT_BOTTOM, "matches", 64.0, TEXT, 0.3);
    let since = format::date(story.since, format::now_ms());
    let line =
        format!("{} won, {} lost and {} kills since {since}", story.won, story.lost, format::grouped(story.kills));
    s.words(pos2(left, big.bottom() - 4.0 * unit), Align2::LEFT_TOP, &line, theme::medium(22.0), SOFT, 0.5);

    // Every match as a tower: its height is the combat score.
    let ground = room.bottom() - 84.0;
    let reach = (ground - big.bottom() - 90.0 * unit).max(60.0);
    let top = story.bars.iter().map(|b| b.acs).fold(1.0, f64::max);
    let lane = (room.width() - s.pad() * 2.0) / count as f32;
    for (index, bar) in story.bars.iter().enumerate() {
        let grown = ease(s.at, 0.3 + 1.2 * index as f32 / count as f32, 0.6);
        let height = (bar.acs / top) as f32 * reach * grown;
        let x = left + lane * index as f32;
        let gap = (lane * 0.22).min(6.0);
        let tower = Rect::from_min_max(pos2(x, ground - height), pos2(x + lane - gap, ground));
        s.ui.painter().rect_filled(
            tower,
            CornerRadius { sw: 0, se: 0, ..CornerRadius::same(3) },
            result_color(bar.result),
        );
    }
    let key = "Each bar is a match, oldest first. Green is won, red is lost, and taller means a higher combat score.";
    s.words(pos2(left, ground + 10.0), Align2::LEFT_TOP, key, theme::body(14.0), SOFT, 1.0);
    format!("{opening} {count} matches: {line}")
}

/// What the giant word is about, above it.
fn lead(s: &Screen, words: &str) {
    let corner = pos2(s.room.left() + s.pad(), s.room.top() + 92.0 * s.unit);
    s.words(corner, Align2::LEFT_TOP, words, theme::medium(24.0), TEXT, 0.0);
}

/// A figure and what it counts at the foot of the scene, at either side.
fn figure(s: &Screen, right: bool, value: &str, label: &str) {
    let (x, align) = if right {
        (s.room.right() - s.pad(), Align2::RIGHT_BOTTOM)
    } else {
        (s.room.left() + s.pad(), Align2::LEFT_BOTTOM)
    };
    let label = s.words(pos2(x, s.room.bottom() - 58.0), align, label, theme::body(18.0), SOFT, 0.7);
    s.poster(pos2(x, label.top()), align, value, 84.0, TEXT, 0.6);
}

fn agent(s: &Screen, story: &Story) -> String {
    let who = &story.agent;
    s.wall(&story.map.name, 0.8);
    s.agent(&who.name, 0.5, 1020.0, true);
    s.floor(0.5);
    lead(s, "Your go-to agent is");
    figure(s, false, &who.games.to_string(), &format!("of your {} matches", story.bars.len()));
    figure(s, true, &format!("{}\u{2013}{}", who.won, who.lost), "Won and lost");
    let games = format!("{} of your {} matches", who.games, story.bars.len());
    format!("Your go-to agent is {}: {games}, {} won and {} lost", who.name, who.won, who.lost)
}

fn map(s: &Screen, story: &Story) -> String {
    let place = &story.map;
    s.wall(&place.name, 0.12);
    let sway = stage::sway(s.ui);
    let ceiling = s.room.with_max_y(lerp(s.room.y_range(), 0.3));
    art::wash_down(s.ui, ceiling, BG.gamma_multiply(0.7), Color32::TRANSPARENT);
    s.floor(0.35);
    let word = place.name.to_uppercase();
    let at = s.room.center() + vec2(0.0, -s.room.height() * 0.08) + sway * -14.0;
    s.poster(at, Align2::CENTER_CENTER, &word, 420.0, TEXT, 0.1);
    let words = if story.best_map { "The map you win most on is" } else { "The map you play most is" };
    lead(s, words);
    figure(s, false, &place.games.to_string(), "Matches there");
    figure(s, true, &format!("{}\u{2013}{}", place.won, place.lost), "Won and lost");
    format!("{words} {}: {} matches, {} won and {} lost", place.name, place.games, place.won, place.lost)
}

fn climb(s: &Screen, story: &Story, climb: &Climb) -> String {
    let (room, unit) = (s.room, s.unit);
    let finish = Finish::of(&climb.high);
    s.wall(&story.map.name, 0.88);
    stage::glow(
        s.ui,
        pos2(room.right() - 300.0 * unit, room.top() + 260.0 * unit),
        Vec2::splat(520.0 * unit),
        finish.color,
        0.42,
    );
    stage::motes(s.ui, room, finish.color);
    let left = room.left() + s.pad();
    let top = room.top() + 92.0 * unit;
    s.words(pos2(left, top), Align2::LEFT_TOP, "Your highest point was", theme::medium(24.0), TEXT, 0.0);
    let high = rank::label(&climb.high);
    let name = s.poster(pos2(left, top + 30.0 * unit), Align2::LEFT_TOP, &high, 112.0, TEXT, 0.1);
    let line = format!(
        "{}You started at {} and you're {} now.",
        climb.high.rr.map_or(String::new(), |rr| format!("{rr} RR. ")),
        rank::label(&climb.from),
        rank::label(&climb.to)
    );
    s.words(name.left_bottom() + vec2(0.0, 6.0), Align2::LEFT_TOP, &line, theme::medium(22.0), SOFT, 0.4);
    let grown = ease(s.at, 0.2, 0.9);
    let emblem = Rect::from_center_size(
        pos2(room.right() - 220.0 * unit, room.top() + 230.0 * unit),
        Vec2::splat(260.0 * unit * (0.8 + 0.2 * grown)),
    );
    art::rank_emblem(s.ui, emblem, &climb.high);

    let plot =
        Rect::from_min_max(pos2(left, room.top() + 400.0 * unit), pos2(room.right() - s.pad(), room.bottom() - 92.0));
    let points = &climb.points;
    let ends = |value: fn(&(i64, f64)) -> f64| {
        points.iter().map(value).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)))
    };
    let ((start, end), (low, top)) = (ends(|p| p.0 as f64), ends(|p| p.1));
    let line: Vec<Pos2> = points
        .iter()
        .map(|(when, points)| {
            let x = (*when as f64 - start) / (end - start).max(1.0);
            let y = (points - low) / (top - low).max(1.0);
            pos2(lerp(plot.x_range(), x as f32), lerp(plot.bottom()..=plot.top(), y as f32))
        })
        .collect();
    // Drawn from the left, with light under it.
    let drawn = lerp(plot.x_range(), ease(s.at, 0.5, 2.2)) + 8.0;
    let ink = s.ui.painter().with_clip_rect(Rect::everything_left_of(drawn).intersect(room));
    let mut under = eframe::egui::Mesh::default();
    for pair in line.windows(2) {
        let from = under.vertices.len() as u32;
        for spot in pair {
            under.colored_vertex(*spot, finish.color.gamma_multiply(0.3));
            under.colored_vertex(pos2(spot.x, plot.bottom() + 20.0), Color32::TRANSPARENT);
        }
        under.add_triangle(from, from + 1, from + 2);
        under.add_triangle(from + 1, from + 2, from + 3);
    }
    ink.add(under);
    for (pair, ends) in line.windows(2).zip(points.windows(2)) {
        ink.line_segment([pair[0], pair[1]], Stroke::new(5.0 * unit, if ends[1].1 < ends[0].1 { LOSS } else { WIN }));
    }
    for spot in &line {
        ink.circle(*spot, 7.0 * unit, TEXT, Stroke::new(3.0 * unit, BG));
    }
    format!(
        "Your highest point was {}. You started at {} and are {} now.",
        rank::standing(&climb.high),
        rank::label(&climb.from),
        rank::label(&climb.to)
    )
}

fn best(s: &Screen, story: &Story) -> String {
    let game = &story.best;
    s.wall(&game.map, 0.62);
    let wash = s.room.with_max_x(lerp(s.room.x_range(), 0.7));
    art::wash(s.ui, wash, BG.gamma_multiply(0.9), Color32::TRANSPARENT);
    s.agent(&game.agent, 0.74, 980.0, false);
    s.floor(0.62);
    let left = s.room.left() + s.pad();
    let top = s.room.top() + 150.0 * s.unit;
    let when = format::date(game.played_at, format::now_ms());
    s.words(pos2(left, top), Align2::LEFT_TOP, "Your best match", theme::medium(24.0), TEXT, 0.0);
    let score = (game.acs * f64::from(ease(s.at, 0.2, 1.3))).round();
    let big = s.poster(pos2(left, top + 24.0 * s.unit), Align2::LEFT_TOP, &format::int(score), 250.0, TEXT, 0.1);
    let line = format!("combat score as {} on {}, {when}", game.agent, game.map);
    let line_at = s.words(big.left_bottom(), Align2::LEFT_TOP, &line, theme::medium(22.0), TEXT, 0.4);
    let kda = format!("{}/{}/{}", game.kills, game.deaths, game.assists);
    let row = line_at.left_bottom() + vec2(0.0, 34.0 * s.unit);
    for (index, (value, label, color)) in [
        (
            format::score(game),
            format::result(game.result),
            if game.result == MatchResult::Other { TEXT } else { result_color(game.result) },
        ),
        (kda.clone(), "K/D/A", TEXT),
        (format::percent(game.headshot_percent), "Headshots", TEXT),
    ]
    .into_iter()
    .enumerate()
    {
        let at = row + vec2(200.0 * index as f32, 0.0) * s.unit;
        let value = s.poster(at, Align2::LEFT_TOP, &value, 42.0, color, 0.6 + 0.1 * index as f32);
        s.words(value.left_bottom() + vec2(0.0, 2.0), Align2::LEFT_TOP, label, theme::body(16.0), SOFT, 0.7);
    }
    format!(
        "Your best match: {} {line}, {kda}, {} {}",
        format::int(game.acs),
        format::result(game.result),
        format::score(game)
    )
}

fn run(s: &Screen, story: &Story) -> String {
    let games = story.run.as_deref().unwrap_or_default();
    let (Some(first), Some(last)) = (games.first(), games.last()) else { return String::new() };
    s.wall(&last.map, 0.82);
    stage::glow(s.ui, s.room.center(), s.room.size() * 0.6, WIN, 0.24);
    stage::motes(s.ui, s.room, WIN);
    let left = s.room.left() + s.pad();
    let top = s.room.top() + 92.0 * s.unit;
    s.words(pos2(left, top), Align2::LEFT_TOP, "At your hottest, you won", theme::medium(24.0), TEXT, 0.0);
    let big = s.poster(pos2(left, top + 24.0 * s.unit), Align2::LEFT_TOP, &games.len().to_string(), 250.0, WIN, 0.1);
    s.poster(big.right_bottom() + vec2(18.0, -38.0) * s.unit, Align2::LEFT_BOTTOM, "in a row", 64.0, TEXT, 0.3);
    let now = format::now_ms();
    let days = format!("From {} to {}", format::date(first.played_at, now), format::date(last.played_at, now));
    s.words(pos2(left, big.bottom() - 4.0 * s.unit), Align2::LEFT_TOP, &days, theme::medium(22.0), SOFT, 0.4);

    // The matches of it; a very long run shows how it ended.
    let shown = &games[games.len().saturating_sub(7)..];
    let gap = 12.0 * s.unit;
    let width = ((s.room.width() - s.pad() * 2.0 + gap) / shown.len() as f32 - gap).min(210.0 * s.unit);
    let row =
        Rect::from_min_max(pos2(left, big.bottom() + 70.0 * s.unit), pos2(s.room.right(), s.room.bottom() - 62.0));
    for (index, game) in shown.iter().enumerate() {
        let grown = ease(s.at, 0.5 + 0.18 * index as f32, 0.6);
        let corner = pos2(row.left() + (width + gap) * index as f32, row.top() + (1.0 - grown) * 60.0 * s.unit);
        let tile = Rect::from_min_size(corner, vec2(width, row.height()));
        let light = art::agent_light(s.ui, &game.agent);
        s.ui.painter().rect_filled(tile, theme::CARD, BG.lerp_to_gamma(light, 0.34).gamma_multiply(grown));
        let frame = tile.shrink2(vec2(1.0, 0.0)).with_max_y(tile.bottom() - 14.0);
        let middle = tile.center().x + 10.0 * s.unit;
        art::agent_figure(s.ui, frame, &game.agent, middle, tile.top() + 16.0 * s.unit, tile.height() * 1.7, grown);
        art::wash_down(s.ui, frame.with_min_y(tile.center().y), Color32::TRANSPARENT, BG.gamma_multiply(0.92 * grown));
        let foot = CornerRadius { nw: 0, ne: 0, ..theme::CARD };
        s.ui.painter().rect_filled(tile.with_min_y(tile.bottom() - 14.0), foot, BG.gamma_multiply(0.92 * grown));
        let score = paint_fitted(
            s.ui,
            tile.left_bottom() + vec2(14.0, -34.0),
            Align2::LEFT_BOTTOM,
            &format::score(game),
            30.0 * s.unit.max(0.8),
            width - 24.0,
            WIN.gamma_multiply(grown),
        );
        let under = pos2(score.left(), tile.bottom() - 13.0);
        s.ui.painter().text(under, Align2::LEFT_BOTTOM, &game.map, theme::body(14.0), SOFT.gamma_multiply(grown));
    }
    format!("At your hottest, you won {} in a row. {days}", games.len())
}

/// The story ends in the player's hands.
fn finale(ui: &mut Ui, data: &Data, view: &View, at: f32, actions: &mut Vec<Action>) {
    let room = ui.max_rect();
    let Some(face) = data.dashboard.data.as_ref().and_then(Face::of) else {
        ui.painter().text(room.center(), Align2::CENTER_CENTER, "That's your story so far.", theme::medium(20.0), EDGE);
        return;
    };
    let finish = Finish::of(&face.rank);
    let grown = ease(at, 0.0, 1.2);
    stage::glow(ui, room.center() - vec2(room.width() * 0.17, 0.0), room.size() * 0.62, finish.color, 0.36 * grown);
    stage::motes(ui, room, finish.color);
    let side =
        Rect::from_min_max(room.min + vec2(40.0, 72.0), pos2(room.left() + room.width() * 0.62, room.bottom() - 60.0));
    let place = foil::fit(side);
    // It arrives small and spinning, and comes to rest facing the player.
    let arriving = place.scale_from_center(0.55 + 0.45 * grown);
    if grown < 1.0 && data.card.front.is_some() {
        let hold = foil::Hold { turn: (1.0 - grown) * std::f32::consts::TAU, ..foil::held(ui, place) };
        foil::draw(ui, arriving, &data.card, finish, hold);
    } else {
        held_card(ui, data, view, place, finish, actions);
    }
    let words = Rect::from_min_size(
        pos2(place.right() + 64.0, room.center().y - 120.0),
        vec2(room.right() - place.right() - 100.0, 300.0),
    );
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(words));
    ui.label(crate::widgets::display("That's you", 56.0));
    ui.add_space(4.0);
    let line = "Your card is made from these matches and changes as you climb.";
    ui.label(crate::widgets::text(line, theme::body(17.0), SOFT));
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if primary(ui, "Share your card").clicked() {
            actions.push(Action::Share(Subject::Player(Box::new(Face { back: view.card_over, ..face }))));
        }
        if secondary(ui, "Play again").clicked() {
            actions.push(Action::Tell(Telling::default()));
        }
    });
    ui.add_space(6.0);
    if quiet(ui, "Back to Overview").clicked() {
        actions.push(Action::Go(Page::Overview));
    }
}

/// The controls in the strip at the top of the window.
pub fn story_controls(ui: &mut Ui, telling: Telling, actions: &mut Vec<Action>) {
    if quiet(ui, "Close story").clicked() {
        actions.push(Action::Go(Page::Overview));
    }
    ui.add_space(12.0);
    if stage::moving(ui) && quiet(ui, if telling.paused { "Play" } else { "Pause" }).clicked() {
        actions.push(Action::Tell(Telling { paused: !telling.paused, ..telling }));
    }
}
