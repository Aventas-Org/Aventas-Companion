//! Small shared pieces.

use aventas_core::api::ApiError;
use aventas_core::model::{Match, MatchResult, Period, ProPrefs, RankRef, Statistics};
use aventas_core::rank;
use eframe::egui::{
    self, Align, Align2, Button, Color32, CornerRadius, FontId, Frame, Layout, Pos2, Rect, Response, RichText, Role,
    Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2,
    text::{LayoutJob, TextFormat},
    vec2,
};

use crate::art;
use crate::format;
use crate::stage;
use crate::state::{Action, Remote};
use crate::theme::{self, BG, EDGE, LOSS, MUTED, NOTICE, PANEL, SOFT, TEXT, WIN};

pub fn text(value: impl Into<String>, font: FontId, color: Color32) -> RichText {
    RichText::new(value).font(font).color(color)
}

pub fn muted(ui: &mut Ui, value: impl Into<String>) -> Response {
    ui.label(text(value, theme::body(14.0), MUTED))
}

/// Poster type is wide, so it is set a little smaller than what it replaces.
const POSTER: f32 = 0.82;

/// Names and headlines, set tight.
pub fn display(value: impl Into<String>, size: f32) -> RichText {
    text(value, theme::poster(size * POSTER), TEXT).extra_letter_spacing(size * -0.025)
}

/// The same for painted text, shrunk until it is no wider than `room`.
pub fn paint_fitted(ui: &Ui, at: Pos2, align: Align2, value: &str, size: f32, room: f32, color: Color32) -> Rect {
    let format = |size: f32| TextFormat {
        extra_letter_spacing: size * -0.025,
        ..TextFormat::simple(theme::poster(size * POSTER), color)
    };
    let lay = |size| ui.painter().layout_job(LayoutJob::single_section(value.to_owned(), format(size)));
    let mut galley = lay(size);
    if galley.size().x > room {
        galley = lay(size * room / galley.size().x);
    }
    let rect = align.anchor_size(at, galley.size());
    ui.painter().galley(rect.min, galley, color);
    rect
}

/// The same as wide as it comes.
pub fn paint_display(ui: &Ui, at: Pos2, align: Align2, value: &str, size: f32, color: Color32) -> Rect {
    paint_fitted(ui, at, align, value, size, f32::INFINITY, color)
}

pub fn title(ui: &mut Ui, value: impl Into<String>) {
    ui.label(display(value, 44.0));
}

pub fn section(ui: &mut Ui, value: &str) {
    ui.add_space(40.0);
    ui.label(display(value, 28.0));
    ui.add_space(6.0);
}

/// Shows keyboard focus on custom-painted controls.
pub fn focus_ring(ui: &Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(response.rect, theme::RADIUS, Stroke::new(2.0, TEXT), StrokeKind::Outside);
    }
}

const BUTTON: Vec2 = vec2(0.0, 38.0);

pub fn primary(ui: &mut Ui, label: &str) -> Response {
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        for (state, fill) in
            [(&mut widgets.inactive, TEXT), (&mut widgets.hovered, Color32::WHITE), (&mut widgets.active, SOFT)]
        {
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
        }
        let words = text(label, theme::semibold(14.0), BG);
        let response = ui.add(Button::new(words).corner_radius(theme::PILL).min_size(BUTTON));
        focus_ring(ui, &response);
        response
    })
    .inner
}

pub fn secondary(ui: &mut Ui, label: &str) -> Response {
    let button = Button::new(label)
        .fill(Color32::from_white_alpha(20))
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(46)))
        .corner_radius(theme::PILL)
        .min_size(BUTTON);
    let response = ui.add(button);
    if response.hovered() {
        ui.painter().rect_filled(response.rect, theme::PILL, Color32::from_white_alpha(16));
    }
    focus_ring(ui, &response);
    response
}

/// Text that acts, for the least important option on a screen.
pub fn quiet(ui: &mut Ui, label: &str) -> Response {
    let response = ui.add(Button::new(text(label, theme::medium(14.0), TEXT)).frame(false));
    // The rule is always there, so it reads as something to click.
    let (r, rule) = (response.rect, if response.hovered() { TEXT } else { EDGE });
    ui.painter().hline(r.x_range(), r.bottom() - 6.0, Stroke::new(1.0, rule));
    focus_ring(ui, &response);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A setting with its explanation on the left and a switch on the right.
pub fn switch(ui: &mut Ui, value: &mut bool, label: &str, detail: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 64.0).min(560.0));
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(text(label, theme::medium(14.0), TEXT));
            ui.label(text(detail, theme::body(13.0), MUTED));
        });
        let (rect, mut response) = ui.allocate_exact_size(vec2(40.0, 24.0), Sense::click());
        if response.clicked() {
            *value = !*value;
            response.mark_changed();
            changed = true;
        }
        let on = *value;
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, label));
        let t = ui.ctx().animate_bool_responsive(response.id, on);
        let track = rect.shrink2(vec2(0.0, 1.0));
        let round = CornerRadius::same(11);
        ui.painter().rect(
            track,
            round,
            if on { TEXT } else { PANEL },
            Stroke::new(1.0, if on { TEXT } else { EDGE }),
            StrokeKind::Inside,
        );
        let x = egui::lerp((track.left() + 11.0)..=(track.right() - 11.0), t);
        ui.painter().circle_filled(pos2(x, track.center().y), 7.0, if on { BG } else { MUTED });
        focus_ring(ui, &response);
    });
    ui.add_space(12.0);
    changed
}

/// A row of mutually exclusive choices, held together by one capsule.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, current: T, options: &[(T, &str)]) -> Option<T> {
    let mut picked = None;
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 18))
        .corner_radius(theme::PILL)
        .inner_margin(3)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (value, label) in options {
                    let on = *value == current;
                    let button = Button::new(text(*label, theme::medium(13.0), if on { BG } else { SOFT }))
                        .fill(if on { TEXT } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .corner_radius(theme::PILL);
                    let response = ui.add(button);
                    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, *label));
                    focus_ring(ui, &response);
                    if response.clicked() && !on {
                        picked = Some(*value);
                    }
                }
            });
        });
    picked
}

pub fn period_picker(ui: &mut Ui, current: Period, actions: &mut Vec<Action>) {
    if let Some(period) = segmented(ui, current, &Period::ALL.map(|p| (p, p.label()))) {
        actions.push(Action::SetPeriod(period));
    }
}

/// A map with an agent in front of it, behind the top of a page.
#[derive(Clone, Copy, Default)]
pub struct Scene<'a> {
    pub map: Option<&'a str>,
    pub agent: Option<&'a str>,
}

/// Where a page's first line starts, below the window buttons.
pub const PAGE_TOP: f32 = 96.0;

/// Paints `scene` from the top of the window, under everything that follows.
/// Call it before anything else on the page.
pub fn backdrop(ui: &mut Ui, scene: Scene, height: f32) {
    if scene.map.is_none() && scene.agent.is_none() {
        return;
    }
    let window = ui.clip_rect();
    let top = ui.cursor().top() - PAGE_TOP;
    let area = Rect::from_min_size(pos2(window.left(), top), vec2(window.width(), height));
    let sway = stage::sway(ui);
    let light = scene.agent.map(|agent| art::agent_light(ui, agent));
    if let Some(light) = light {
        stage::set_light(ui, light);
    }
    if let Some(map) = scene.map {
        // The map is furthest away, so it moves least.
        let mut wall = ui.new_child(UiBuilder::new().max_rect(area));
        wall.set_clip_rect(area.intersect(window));
        art::map_splash(&wall, area.expand(14.0).translate(sway * -6.0), map, CornerRadius::ZERO);
        ui.painter().rect_filled(area, 0, BG.gamma_multiply(if light.is_some() { 0.58 } else { 0.36 }));
    }
    if let Some(agent) = scene.agent {
        // Tall heroes show the agent to the hip; short headers, head and shoulders.
        let width = (height * 1.05).min(window.width() * 0.52);
        // In a narrow window the agent steps partly out of it, clear of the words.
        let aside = if height > 400.0 { ((1200.0 - window.width()) * 0.6).max(0.0) } else { 0.0 };
        let right = window.right() - (window.width() * 0.05).min(90.0) + aside;
        let figure = Rect::from_min_max(pos2(right - width, top + height * 0.07), pos2(right, area.bottom()));
        // Room for capes and rifles, which reach past the agent's own middle.
        let figure = figure.expand2(vec2(width * 0.3, 0.0));
        if let Some(light) = light {
            let source = pos2(figure.center().x, top + height * 0.42) + sway * -10.0;
            stage::glow(ui, source, vec2(width * 0.92, height * 0.66), light, 0.42);
            stage::motes(ui, area.with_min_x(right - width * 1.2), light);
        }
        let figure = figure.translate(vec2(sway.x * 9.0, sway.y.max(0.0) * 5.0));
        art::agent_portrait(ui, figure, agent, if height > 400.0 { 1.5 } else { 2.1 }, CornerRadius::ZERO);
    }
    let words = area.with_max_x(area.left() + area.width() * 0.62);
    art::wash(ui, words, BG.gamma_multiply(0.92), Color32::TRANSPARENT);
    art::wash_down(ui, area.with_min_y(top + height * 0.42), Color32::TRANSPARENT, BG);
}

const FIRST: Scene<'static> = Scene { map: Some("Ascent"), agent: Some("Jett") };

/// A scene that fills the window and stays put while the page scrolls over its
/// left side: the agent, lit, before the map's name. Call it first, then put
/// the page in a [`lane`].
pub fn set(ui: &mut Ui, scene: Scene) {
    set_in(ui, scene, ui.clip_rect());
}

/// The same `height` tall at the top of a page, scrolling away with it.
pub fn opening_set(ui: &mut Ui, scene: Scene, height: f32) {
    let window = ui.clip_rect();
    let top = ui.cursor().top() - PAGE_TOP;
    let area = Rect::from_min_size(pos2(window.left(), top), vec2(window.width(), height));
    set_in(ui, scene, area);
    art::wash_down(ui, area.with_min_y(area.bottom() - height * 0.34), Color32::TRANSPARENT, BG);
}

fn set_in(ui: &mut Ui, scene: Scene, window: Rect) {
    let clip = window.intersect(ui.clip_rect());
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(window));
    ui.set_clip_rect(clip);
    let sway = stage::sway(ui);
    let shown = arrive(ui, ("set", scene.map, scene.agent), 0.45);
    // Someone is always there, even before the first match.
    let scene = if scene.agent.is_none() && scene.map.is_none() { FIRST } else { scene };
    let light = scene.agent.map_or(theme::accent(ui.ctx()), |agent| art::agent_light(ui, agent));
    stage::set_light(ui, light);
    let middle = egui::lerp(window.x_range(), 0.82);
    if let Some(map) = scene.map {
        art::map_splash(ui, window.expand(14.0).translate(sway * -6.0), map, CornerRadius::ZERO);
        ui.painter().rect_filled(window, 0, BG.gamma_multiply(0.8));
        art::wash(ui, window.with_max_x(window.left() + window.width() * 0.7), BG, Color32::TRANSPARENT);
    }
    let source = pos2(middle, window.top() + window.height() * 0.42) + sway * -10.0;
    let reach = vec2(window.width() * 0.44, window.height() * 0.68);
    stage::glow(ui, source, reach, light, 0.5 * shown);
    if let Some(map) = scene.map {
        let word = map.to_uppercase();
        let at = pos2(window.right() - 34.0, window.top() + window.height() * 0.3) + sway * -14.0;
        let ink = light.gamma_multiply(0.3 * shown);
        paint_fitted(ui, at, Align2::RIGHT_CENTER, &word, 260.0, window.width() * 0.36, ink);
    }
    stage::motes(ui, window.with_min_x(window.center().x), light);
    if let Some(agent) = scene.agent {
        let at = middle + sway.x * 10.0 + (1.0 - shown) * 46.0;
        art::agent_figure(
            ui,
            window,
            agent,
            at,
            window.top() + 84.0,
            (window.height() * 1.3).clamp(860.0, 1500.0),
            shown,
        );
    }
    // Cloaks and blades that reach over the lane fall into shadow there.
    let across = |t: f32| egui::lerp(window.x_range(), t);
    let shade = BG.gamma_multiply(0.82);
    art::wash(ui, window.with_min_x(across(0.3)).with_max_x(across(0.57)), Color32::TRANSPARENT, shade);
    art::wash(ui, window.with_min_x(across(0.57)).with_max_x(across(0.73)), shade, Color32::TRANSPARENT);
    let foot = window.with_min_y(window.bottom() - window.height() * 0.3);
    art::wash_down(ui, foot, Color32::TRANSPARENT, BG.gamma_multiply(0.85));
}

/// The left of the window, clear of whoever stands at its right.
pub fn lane(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let width = (ui.available_width() * 0.63).clamp(580.0, 880.0).min(ui.available_width());
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(width);
        add(ui);
    });
}

/// An agent in their own colour, for tiles that carry words at the bottom.
/// `near` runs from 0 to 1 as someone points at it.
pub fn agent_poster(ui: &mut Ui, rect: Rect, name: &str, near: f32) {
    let light = art::agent_light(ui, name);
    ui.painter().rect_filled(rect, theme::CARD, BG.lerp_to_gamma(light, 0.24 + 0.3 * near));
    let frame = rect.shrink2(vec2(1.0, 0.0)).with_max_y(rect.bottom() - 14.0);
    let mut lit = ui.new_child(UiBuilder::new().max_rect(rect));
    lit.set_clip_rect(frame.with_min_y(rect.top() + 6.0).intersect(ui.clip_rect()));
    let head = pos2(rect.center().x, rect.top() + rect.height() * 0.38);
    stage::glow(&lit, head, vec2(rect.width() * 0.7, rect.height() * 0.5), light, 0.45);
    let height = (rect.height() * 1.6).max(rect.width() * 1.5) * (1.0 + 0.06 * near);
    art::agent_figure(ui, frame, name, rect.center().x, rect.top() + rect.height() * 0.06 - 6.0 * near, height, 1.0);
    poster_foot(ui, rect);
}

/// The dark a poster's words stand on.
pub fn poster_foot(ui: &Ui, rect: Rect) {
    let ground = BG.gamma_multiply(0.93);
    let base = rect.with_min_y(rect.bottom() - 14.0);
    let fade = Rect::from_min_max(pos2(rect.left(), rect.top() + rect.height() * 0.42), base.right_top());
    art::wash_down(ui, fade, Color32::TRANSPARENT, ground);
    ui.painter().rect_filled(base, CornerRadius { nw: 0, ne: 0, ..theme::CARD }, ground);
}

pub struct Figure {
    pub label: &'static str,
    pub value: String,
    /// Pre-formatted change and whether it is an improvement.
    pub change: Option<(String, bool)>,
}

impl Figure {
    pub fn new(label: &'static str, value: String) -> Self {
        Self { label, value, change: None }
    }

    pub fn change(mut self, text: Option<String>, better: bool) -> Self {
        self.change = text.map(|t| (t, better));
        self
    }
}

/// Headline numbers side by side, each over its own name.
pub fn figures(ui: &mut Ui, items: &[Figure]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 74.0), Sense::hover());
    let width = (rect.width() / items.len() as f32).min(210.0);
    for (index, item) in items.iter().enumerate() {
        let left = rect.left() + width * index as f32;
        let change = item.change.as_ref().map_or(0.0, |_| 44.0);
        let base = pos2(left, rect.top() + 46.0);
        let room = width - 14.0 - change;
        let value = paint_fitted(ui, base, Align2::LEFT_BOTTOM, &item.value, 38.0, room, TEXT);
        if let Some((change, better)) = &item.change {
            let at = value.right_bottom() + vec2(8.0, -7.0);
            let color = if *better { WIN } else { LOSS };
            ui.painter().text(at, Align2::LEFT_BOTTOM, change, theme::number(13.0), color);
        }
        ui.painter().text(base + vec2(0.0, 2.0), Align2::LEFT_TOP, item.label, theme::body(14.0), SOFT);
        let cell = Rect::from_min_size(pos2(left, rect.top()), vec2(width, rect.height()));
        let spoken = format!("{}: {}", item.label, item.value);
        ui.interact(cell, ui.scope_id().with(("figure", index, item.label)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    }
}

/// Runs from 0 to 1 when something first appears, and again if it returns.
/// Always 1 when Windows animations are off.
pub fn arrive(ui: &Ui, id: impl std::hash::Hash + std::fmt::Debug, seconds: f32) -> f32 {
    if ui.style().animation_time == 0.0 {
        return 1.0;
    }
    let ctx = ui.ctx();
    let (id, now, frame) = (egui::Id::unique(("arrive", id)), ctx.input(|i| i.time), ctx.cumulative_frame_nr());
    let start = ctx.data_mut(|data| {
        let (start, last) = data.get_temp::<(f64, u64)>(id).unwrap_or((now, 0));
        let start = if last + 1 < frame { now } else { start };
        data.insert_temp(id, (start, frame));
        start
    });
    let t = ((now - start) as f32 / seconds).clamp(0.0, 1.0);
    if t < 1.0 {
        ctx.request_repaint();
    }
    1.0 - (1.0 - t).powi(3)
}

const HERO: f32 = 424.0;
/// More of it where there is an invitation under the rank.
const INVITED: f32 = 44.0;

pub struct Hero<'a> {
    pub name: &'a str,
    pub tag: Option<&'a str>,
    pub rank: &'a RankRef,
    pub peak: &'a RankRef,
    /// Shown beside the player's own name while they have Pro.
    pub pro: Option<&'a ProPrefs>,
    pub scene: Scene<'a>,
    /// RR won or lost lately, and over how many ranked games.
    pub lately: Option<(i32, usize)>,
    pub statistics: &'a Statistics,
    /// Whether to show how the last games compare with the ones before.
    pub changes: bool,
}

/// Opens a player's page: who they are and where they stand, over the full
/// width of the window. `controls` go under the name, `invite` under the rank.
pub fn hero(ui: &mut Ui, hero: &Hero, controls: impl FnOnce(&mut Ui), invite: Option<impl FnOnce(&mut Ui, Rect)>) {
    let more = if invite.is_some() { INVITED } else { 0.0 };
    backdrop(ui, hero.scene, 648.0 + more);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), HERO + more), Sense::hover());
    let who = &mut ui.new_child(UiBuilder::new().max_rect(area));
    who.spacing_mut().item_spacing.y = 8.0;
    who.horizontal(|ui| {
        ui.label(display(hero.name, 44.0));
        if let Some(tag) = hero.tag {
            ui.label(text(format!("#{tag}"), theme::body(22.0), SOFT));
        }
        if let Some(look) = hero.pro {
            pro_marks(ui, look);
        }
    });
    who.horizontal(controls);
    standing(ui, area.with_min_y(area.top() + 116.0), hero);
    averages(ui, area.with_min_y(area.top() + 340.0 + more), hero);
    if let Some(invite) = invite {
        invite(ui, area.with_min_y(area.top() + 320.0));
    }
}

/// "Pro", then the title and badge the member picked.
fn pro_marks(ui: &mut Ui, look: &ProPrefs) {
    let accent = theme::accent(ui.ctx());
    ui.add_space(6.0);
    let (pill, response) = ui.allocate_exact_size(vec2(42.0, 22.0), Sense::hover());
    ui.painter().rect_filled(pill, theme::PILL, accent);
    ui.painter().text(pill.center(), Align2::CENTER_CENTER, "Pro", theme::semibold(13.0), BG);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, "Aventas Pro member"));
    let badge = look.badge_name().map(|name| format!("{name} badge"));
    let words: Vec<_> = look.title.iter().cloned().chain(badge).collect();
    if !words.is_empty() {
        ui.label(text(words.join(", "), theme::medium(15.0), TEXT));
    }
}

/// The emblem, with RR as the biggest thing on the page.
fn standing(ui: &Ui, area: Rect, hero: &Hero) {
    const EMBLEM: f32 = 132.0;
    let painter = ui.painter();
    let label = rank::label(hero.rank);
    let drawn = art::rank_emblem(ui, Rect::from_min_size(area.min, Vec2::splat(EMBLEM)), hero.rank);
    let left = area.left() + if drawn { EMBLEM + 26.0 } else { 0.0 };
    // Without RR the rank itself is the biggest thing.
    let (size, drop) = if hero.rank.rr.is_some() { (22.0, -2.0) } else { (64.0, 34.0) };
    let name = paint_display(ui, pos2(left, area.top() + drop), Align2::LEFT_TOP, &label, size, TEXT);
    let peak = format!("Peak {}", rank::label(hero.peak));
    painter.text(name.right_bottom() + vec2(14.0, -3.0), Align2::LEFT_BOTTOM, &peak, theme::body(14.0), SOFT);
    // Figures sit on the emblem's own base line.
    let base = area.top() + EMBLEM + 20.0;
    // Counts up with the bar below it.
    let along = arrive(ui, "rank", 0.9);
    if let Some(rr) = hero.rank.rr {
        let points = ((rr as f32 * along).round() as i32).to_string();
        let points = paint_display(ui, pos2(left - 6.0, base), Align2::LEFT_BOTTOM, &points, 116.0, TEXT);
        paint_display(ui, pos2(points.right() + 2.0, base - 21.0), Align2::LEFT_BOTTOM, "RR", 26.0, TEXT);
    }

    let bar = Rect::from_min_size(pos2(area.left(), area.top() + 152.0), vec2(440.0, 6.0));
    if let Some(rr) = hero.rank.rr {
        let filled = bar.width() * (rr as f32 / 100.0).clamp(0.0, 1.0) * along;
        painter.rect_filled(bar, CornerRadius::same(3), Color32::from_white_alpha(40));
        let fill = if hero.pro.is_some() { theme::accent(ui.ctx()) } else { TEXT };
        painter.rect_filled(bar.with_max_x(bar.left() + filled), CornerRadius::same(3), fill);
    }

    let mut line = LayoutJob::default();
    let mut say = |words: &str, color| line.append(words, 0.0, TextFormat::simple(theme::body(16.0), color));
    if let Some((next, left)) = rank::next(hero.rank) {
        say(&format!("{left} RR to {next}. "), TEXT);
    }
    if let Some((change, games)) = hero.lately {
        let games = format!(" over the last {games} ranked games.");
        match change {
            0 => say(&format!("Level{games}"), TEXT),
            _ => {
                let (word, color) = if change > 0 { ("Up ", WIN) } else { ("Down ", LOSS) };
                say(word, TEXT);
                say(&format!("{} RR", change.abs()), color);
                say(&games, TEXT);
            }
        }
    }
    let sentence = line.text.clone();
    let galley = painter.layout_job(line);
    painter.galley(bar.left_bottom() + vec2(0.0, 12.0), galley, TEXT);
    let spoken = format!("{}. {peak}. {sentence}", rank::standing(hero.rank));
    ui.interact(area.with_max_y(bar.bottom() + 34.0), ui.scope_id().with("rank"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
}

fn averages(ui: &Ui, area: Rect, hero: &Hero) {
    let (s, d) = (hero.statistics, &hero.statistics.deltas);
    let items = [
        ("Win rate", format::percent(s.win_rate), d.win_rate_pts, format::signed(d.win_rate_pts, 0, " pts")),
        ("K/D", format::ratio(s.kd), d.kd, format::signed(d.kd, 2, "")),
        ("Combat score", format::int(s.acs), d.acs_pct, format::signed(d.acs_pct, 0, "%")),
        ("Headshots", format::percent(s.headshot_percent), 0.0, None),
    ];
    for (index, (label, value, change, words)) in items.into_iter().enumerate() {
        let left = area.left() + 138.0 * index as f32;
        let figure = paint_display(ui, pos2(left, area.top()), Align2::LEFT_TOP, &value, 28.0, TEXT);
        if let Some(words) = words.filter(|_| hero.changes) {
            let color = if change > 0.0 { WIN } else { LOSS };
            let at = figure.right_bottom() + vec2(8.0, -5.0);
            ui.painter().text(at, Align2::LEFT_BOTTOM, words, theme::number(13.0), color);
        }
        ui.painter().text(pos2(left, figure.bottom() + 2.0), Align2::LEFT_TOP, label, theme::body(14.0), SOFT);
        let cell = Rect::from_min_size(pos2(left, area.top()), vec2(130.0, 60.0));
        ui.interact(cell, ui.scope_id().with(("average", index)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{label}: {value}")));
    }
    if hero.changes {
        let note = "Changes compare your last 10 ranked games with the 10 before.";
        ui.painter().text(area.min + vec2(0.0, 62.0), Align2::LEFT_TOP, note, theme::body(13.0), MUTED);
    }
}

const TILE: Vec2 = vec2(168.0, 206.0);

/// How many [`match_tiles`] fit side by side.
pub fn tiles_across(width: f32) -> usize {
    ((width + 10.0) / (TILE.x + 10.0)) as usize
}

/// Matches as pictures, newest first, in as many rows as they need. Returns
/// the one clicked.
pub fn match_tiles<'a>(ui: &mut Ui, games: &[&'a Match], now: i64) -> Option<&'a Match> {
    let mut clicked = None;
    let across = tiles_across(ui.available_width()).clamp(1, 6);
    let width = (ui.available_width() + 10.0) / across as f32 - 10.0;
    ui.spacing_mut().item_spacing = Vec2::splat(10.0);
    for row in games.chunks(across) {
        ui.horizontal(|ui| {
            for game in row {
                if match_tile(ui, vec2(width, TILE.y), game, now) {
                    clicked = Some(*game);
                }
            }
        });
    }
    clicked
}

fn match_tile(ui: &mut Ui, size: Vec2, game: &Match, now: i64) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let (change, color) = rr(game);
    response.widget_info(|| {
        let result = format::result(game.result);
        let score = format::score(game);
        let kda = format!("{}/{}/{}", game.kills, game.deaths, game.assists);
        let words = format!("Match {result} on {} as {}, {score}, {kda}, {change}", game.map, game.agent);
        WidgetInfo::labeled(Role::Button, true, words)
    });
    if !ui.is_rect_visible(rect) {
        return response.clicked();
    }
    let hot = response.hovered() || response.has_focus();
    art::map_splash(ui, rect, &game.map, theme::CARD);
    let painter = &ui.painter().clone();
    let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot);
    painter.rect_filled(rect, theme::CARD, BG.gamma_multiply(0.5 - 0.15 * near));
    let light = art::agent_light(ui, &game.agent);
    let mut lit = ui.new_child(UiBuilder::new().max_rect(rect));
    lit.set_clip_rect(rect.shrink(1.0).intersect(ui.clip_rect()));
    let middle = rect.center().x + 14.0;
    stage::glow(&lit, pos2(middle, rect.top() + 78.0), Vec2::splat(120.0), light, 0.3 + 0.25 * near);
    // The agent steps up to whoever is pointing at it.
    let height = 330.0 + 26.0 * near;
    let frame = rect.with_min_y(rect.top() + 2.0);
    if !art::agent_figure(&lit, frame, &game.agent, middle, rect.top() + 14.0 - 6.0 * near, height, 1.0) {
        art::agent_icon(ui, Rect::from_min_size(rect.min + vec2(14.0, 14.0), Vec2::splat(38.0)), &game.agent);
    }
    // The bottom corners are drawn solid, so the fade can be square above them.
    let foot = rect.with_min_y(rect.bottom() - 14.0);
    let ground = BG.gamma_multiply(0.94);
    art::wash_down(
        ui,
        Rect::from_min_max(pos2(rect.left(), rect.top() + 56.0), foot.right_top()),
        Color32::TRANSPARENT,
        ground,
    );
    painter.rect_filled(foot, CornerRadius { nw: 0, ne: 0, ..theme::CARD }, ground);
    // Clipping a full tile's outline gives the edge its rounded ends.
    painter.with_clip_rect(rect.with_min_y(rect.bottom() - 4.0)).rect_filled(
        rect,
        theme::CARD,
        result_color(game.result),
    );

    let (left, right) = (rect.left() + 14.0, rect.right() - 14.0);
    let y = rect.bottom() - 18.0;
    let kda = format!("{}/{}/{}", game.kills, game.deaths, game.assists);
    painter.text(pos2(left, y), Align2::LEFT_BOTTOM, kda, theme::number(14.0), TEXT);
    painter.text(pos2(right, y), Align2::RIGHT_BOTTOM, change, theme::semibold(14.0), color);
    let score = match game.result {
        MatchResult::Other => TEXT,
        result => result_color(result),
    };
    let score = paint_display(ui, pos2(left, y - 19.0), Align2::LEFT_BOTTOM, &format::score(game), 28.0, score);
    let when = format!("{}, {}", game.map, format::recent(game.played_at, now));
    painter.text(pos2(left, score.top() - 2.0), Align2::LEFT_BOTTOM, when, theme::body(13.0), SOFT);
    if hot {
        painter.rect_stroke(rect, theme::CARD, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    }
    focus_ring(ui, &response);
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// The RR a match was worth, or its mode where RR isn't at stake.
pub fn rr(game: &Match) -> (String, Color32) {
    match game.rr_change {
        Some(change) if game.competitive() => {
            let words = format::signed(f64::from(change), 0, " RR").unwrap_or_else(|| "0 RR".into());
            (words, if change < 0 { LOSS } else { WIN })
        }
        _ => (format::title_case(&game.mode), MUTED),
    }
}

/// A share of the available width, from 0 to 100.
pub fn meter(ui: &mut Ui, width: f32, percent: f64, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let filled = rect.width() * (percent as f32 / 100.0).clamp(0.0, 1.0);
    ui.painter().rect_filled(rect, CornerRadius::same(3), Color32::from_white_alpha(34));
    ui.painter().rect_filled(rect.with_max_x(rect.left() + filled), CornerRadius::same(3), color);
}

pub fn result_color(result: MatchResult) -> Color32 {
    match result {
        MatchResult::Victory => WIN,
        MatchResult::Defeat => LOSS,
        MatchResult::Other => EDGE,
    }
}

/// A centred message with room for one or two next steps.
pub fn message(ui: &mut Ui, heading: &str, detail: &str, add: impl FnOnce(&mut Ui)) {
    ui.add_space((ui.available_height() * 0.22).clamp(24.0, 160.0));
    ui.vertical(|ui| {
        ui.set_max_width(ui.available_width().min(600.0));
        ui.label(display(heading, 64.0));
        ui.label(text(detail, theme::body(16.0), SOFT));
        ui.add_space(12.0);
        add(ui);
    });
}

/// Quiet placeholder rows. No shimmer: most loads finish before it would read.
pub fn skeleton(ui: &mut Ui) {
    for width in [0.35, 1.0, 1.0, 0.8, 0.9] {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
        let bar = Rect::from_min_size(rect.min, vec2(rect.width() * width, 18.0));
        ui.painter().rect_filled(bar, CornerRadius::same(4), PANEL);
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
}

pub fn failure(ui: &mut Ui, error: &ApiError, actions: &mut Vec<Action>) {
    let heading = match error {
        ApiError::NotLaunched => "Companion isn't open yet",
        ApiError::Offline => "You're offline",
        ApiError::NotFound => "Nothing here",
        _ => "This didn't load",
    };
    let detail = match error {
        ApiError::NotLaunched => {
            "Your stats will appear here once it launches. Until then, you can look around with sample data.".into()
        }
        other => other.to_string(),
    };
    message(ui, heading, &detail, |ui| {
        if primary(ui, "Try again").clicked() {
            actions.push(Action::Refresh);
        }
        if *error == ApiError::NotLaunched && quiet(ui, "View sample data").clicked() {
            actions.push(Action::ViewSample);
        }
    });
}

/// Draws loaded data, or the right stand-in. A failed refresh keeps the old
/// data on screen under a notice.
pub fn remote<T>(
    ui: &mut Ui,
    value: &Remote<T>,
    actions: &mut Vec<Action>,
    show: impl FnOnce(&mut Ui, &T, &mut Vec<Action>),
) {
    match (&value.data, &value.error) {
        (Some(data), error) => {
            if let Some(error) = error {
                ui.horizontal(|ui| {
                    ui.label(text(format!("Showing earlier data. {error}"), theme::body(13.0), NOTICE));
                });
            }
            show(ui, data, actions);
        }
        (None, Some(error)) => failure(ui, error, actions),
        (None, None) => skeleton(ui),
    }
}

/// Newest-first results as small filled squares with letters.
pub fn form_strip(ui: &mut Ui, results: &[MatchResult]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (index, result) in results.iter().enumerate() {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(4), result_color(*result));
            let word = format::result(*result);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, &word[..1], theme::semibold(12.0), BG);
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("Match {}: {word}", index + 1)));
        }
    });
}
