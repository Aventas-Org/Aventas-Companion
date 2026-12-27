//! Small shared pieces.

use aventas_core::api::ApiError;
use aventas_core::model::{MatchResult, Period, RankRef, Statistics};
use aventas_core::rank;
use eframe::egui::{
    self, Align, Align2, Button, Color32, CornerRadius, FontId, Layout, Rect, Response, RichText, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use crate::art;
use crate::format;
use crate::state::{Action, Remote};
use crate::theme::{self, BG, EDGE, GOLD, GOLD_HOVER, LINE, LOSS, MUTED, PANEL, TEXT, WIN};

pub fn text(value: impl Into<String>, font: FontId, color: Color32) -> RichText {
    RichText::new(value).font(font).color(color)
}

pub fn muted(ui: &mut Ui, value: impl Into<String>) -> Response {
    ui.label(text(value, theme::body(14.0), MUTED))
}

pub fn title(ui: &mut Ui, value: impl Into<String>) {
    ui.label(text(value, theme::semibold(26.0), TEXT));
}

pub fn section(ui: &mut Ui, value: &str) {
    ui.add_space(24.0);
    ui.label(text(value, theme::semibold(16.0), TEXT));
    ui.add_space(2.0);
}

/// Shows keyboard focus on custom-painted controls.
pub fn focus_ring(ui: &Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(response.rect, theme::RADIUS, Stroke::new(2.0, GOLD), StrokeKind::Inside);
    }
}

pub fn primary(ui: &mut Ui, label: &str) -> Response {
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        for (state, fill) in
            [(&mut widgets.inactive, GOLD), (&mut widgets.hovered, GOLD_HOVER), (&mut widgets.active, GOLD_HOVER)]
        {
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
        }
        let response = ui.add(Button::new(text(label, theme::semibold(14.0), BG)));
        focus_ring(ui, &response);
        response
    })
    .inner
}

pub fn secondary(ui: &mut Ui, label: &str) -> Response {
    let response = ui.button(label);
    focus_ring(ui, &response);
    response
}

/// Text that acts, for the least important option on a screen.
pub fn quiet(ui: &mut Ui, label: &str) -> Response {
    let response = ui.add(Button::new(text(label, theme::medium(14.0), GOLD)).frame(false));
    if response.hovered() {
        let r = response.rect;
        ui.painter().hline(r.x_range(), r.bottom() - 6.0, Stroke::new(1.0, GOLD));
    }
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
            if on { GOLD } else { PANEL },
            Stroke::new(1.0, if on { GOLD } else { EDGE }),
            StrokeKind::Inside,
        );
        let x = egui::lerp((track.left() + 11.0)..=(track.right() - 11.0), t);
        ui.painter().circle_filled(pos2(x, track.center().y), 7.0, if on { BG } else { MUTED });
        focus_ring(ui, &response);
    });
    ui.add_space(12.0);
    changed
}

/// A row of mutually exclusive choices.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, current: T, options: &[(T, &str)]) -> Option<T> {
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (value, label) in options {
            let on = *value == current;
            let button = Button::new(text(*label, theme::medium(13.0), if on { TEXT } else { MUTED }))
                .fill(if on { theme::HOVER } else { Color32::TRANSPARENT })
                .stroke(Stroke::new(1.0, if on { EDGE } else { Color32::TRANSPARENT }));
            let response = ui.add(button);
            response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, *label));
            focus_ring(ui, &response);
            if response.clicked() && !on {
                picked = Some(*value);
            }
        }
    });
    picked
}

pub fn period_picker(ui: &mut Ui, current: Period, actions: &mut Vec<Action>) {
    if let Some(period) = segmented(ui, current, &Period::ALL.map(|p| (p, p.label()))) {
        actions.push(Action::SetPeriod(period));
    }
}

/// Page title on the left, controls on the right.
pub fn header(ui: &mut Ui, name: &str, controls: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        title(ui, name);
        ui.with_layout(Layout::right_to_left(Align::Center), controls);
    });
    ui.add_space(12.0);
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

/// Headline numbers in one strip.
pub fn figures(ui: &mut Ui, items: &[Figure]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 72.0), Sense::hover());
    let width = rect.width() / items.len() as f32;
    let painter = ui.painter();
    for (index, item) in items.iter().enumerate() {
        let left = rect.left() + width * index as f32;
        let x = if index == 0 { left } else { left + 20.0 };
        if index > 0 {
            painter.vline(left, rect.y_range().shrink(14.0), Stroke::new(1.0, LINE));
        }
        painter.text(pos2(x, rect.top() + 14.0), Align2::LEFT_TOP, item.label, theme::body(13.0), MUTED);
        let value =
            painter.text(pos2(x, rect.bottom() - 11.0), Align2::LEFT_BOTTOM, &item.value, theme::number(24.0), TEXT);
        if let Some((change, better)) = &item.change {
            let color = if *better { WIN } else { LOSS };
            painter.text(
                pos2(value.right() + 8.0, value.bottom() - 4.0),
                Align2::LEFT_BOTTOM,
                change,
                theme::number(13.0),
                color,
            );
        }
        let cell = Rect::from_min_size(pos2(left, rect.top()), vec2(width, rect.height()));
        let spoken = format!("{}: {}", item.label, item.value);
        ui.interact(cell, ui.scope_id().with(("figure", index, item.label)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    }
}

pub fn statistics_strip(ui: &mut Ui, s: &Statistics, with_changes: bool) {
    let d = &s.deltas;
    let change = |value: f64, decimals, unit| if with_changes { format::signed(value, decimals, unit) } else { None };
    figures(
        ui,
        &[
            Figure::new("Win rate", format::percent(s.win_rate))
                .change(change(d.win_rate_pts, 0, " pts"), d.win_rate_pts > 0.0),
            Figure::new("K/D", format::ratio(s.kd)).change(change(d.kd, 2, ""), d.kd > 0.0),
            Figure::new("Combat score", format::int(s.acs)).change(change(d.acs_pct, 0, "%"), d.acs_pct > 0.0),
            Figure::new("Damage per round", format::int(s.adr)).change(change(d.adr_pct, 0, "%"), d.adr_pct > 0.0),
            Figure::new("Headshots", format::percent(s.headshot_percent)),
        ],
    );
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

pub const HERO: f32 = 234.0;

pub struct Hero<'a> {
    pub name: &'a str,
    pub tag: Option<&'a str>,
    pub detail: String,
    pub rank: &'a RankRef,
    pub peak: &'a RankRef,
    /// The scene: a map, with an agent in front of it.
    pub map: Option<&'a str>,
    pub agent: Option<&'a str>,
}

/// Opens a player's page: who they are and where they stand, across the full
/// width of the window. `controls` go under the name.
pub fn hero(ui: &mut Ui, hero: &Hero, controls: impl FnOnce(&mut Ui)) {
    let window = ui.clip_rect();
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), HERO), Sense::hover());
    // Past the page margins on every side but the bottom.
    let scene = Rect::from_min_max(pos2(window.left(), area.top() - 60.0), pos2(window.right(), area.bottom()));
    if let Some(map) = hero.map {
        art::map_splash(ui, scene, map, CornerRadius::ZERO);
        ui.painter().rect_filled(scene, CornerRadius::ZERO, BG.gamma_multiply(0.45));
        art::wash(ui, scene.with_max_x(scene.center().x), BG.gamma_multiply(0.85), Color32::TRANSPARENT);
        art::wash(ui, scene.with_min_x(area.right() - 380.0), Color32::TRANSPARENT, BG.gamma_multiply(0.8));
    }
    if let Some(agent) = hero.agent {
        let right = area.right() - 215.0;
        let figure = Rect::from_min_max(pos2(right - 300.0, area.top() - 14.0), pos2(right, scene.bottom()));
        art::agent_portrait(ui, figure, agent, 1.75, CornerRadius::ZERO);
    }
    art::wash_down(ui, scene.with_min_y(scene.bottom() - 120.0), Color32::TRANSPARENT, BG);

    let left = Rect::from_min_max(area.min + vec2(0.0, 40.0), pos2(area.right() - 400.0, area.bottom()));
    let who = &mut ui.new_child(UiBuilder::new().max_rect(left));
    who.spacing_mut().item_spacing.y = 6.0;
    who.horizontal(|ui| {
        ui.label(text(hero.name, theme::semibold(44.0), TEXT));
        if let Some(tag) = hero.tag {
            ui.label(text(format!("#{tag}"), theme::body(24.0), MUTED));
        }
    });
    who.label(text(&hero.detail, theme::body(14.0), TEXT));
    who.add_space(12.0);
    who.horizontal(controls);

    standing(ui, area, hero);
}

/// Rank at the right of the hero, with RR as the biggest thing on the page.
fn standing(ui: &Ui, area: Rect, hero: &Hero) {
    let painter = ui.painter();
    let right = area.right();
    let label = rank::label(hero.rank);
    let name = painter.text(pos2(right, area.top() + 30.0), Align2::RIGHT_CENTER, &label, theme::semibold(20.0), TEXT);
    art::rank_emblem(
        ui,
        Rect::from_center_size(pos2(name.left() - 26.0, name.center().y), Vec2::splat(36.0)),
        hero.rank,
    );
    let unit = painter.text(pos2(right, area.top() + 138.0), Align2::RIGHT_BOTTOM, "RR", theme::semibold(24.0), TEXT);
    painter.text(
        pos2(unit.left() - 6.0, area.top() + 156.0),
        Align2::RIGHT_BOTTOM,
        hero.rank.rr,
        theme::semibold(104.0),
        TEXT,
    );

    let bar = Rect::from_min_max(pos2(right - 190.0, area.top() + 162.0), pos2(right, area.top() + 168.0));
    let filled = bar.width() * (hero.rank.rr as f32 / 100.0).clamp(0.0, 1.0) * arrive(ui, "rank", 0.6);
    painter.rect_filled(bar, CornerRadius::same(3), EDGE);
    painter.rect_filled(bar.with_max_x(bar.left() + filled), CornerRadius::same(3), GOLD);
    let next = rank::next(hero.rank).map(|(name, rr)| format!("{rr} RR to {name}"));
    let peak = format!("Peak {}", rank::label(hero.peak));
    let mut y = bar.bottom() + 10.0;
    for line in next.iter().chain([&peak]) {
        y = painter.text(pos2(right, y), Align2::RIGHT_TOP, line, theme::body(14.0), TEXT).bottom() + 4.0;
    }
    let spoken = format!("{label}, {} RR. {peak}", hero.rank.rr);
    ui.interact(
        Rect::from_min_max(pos2(right - 190.0, area.top()), pos2(right, y)),
        ui.scope_id().with("rank"),
        Sense::hover(),
    )
    .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
}

/// A titled part of a side panel, with a rule above all but the first.
pub fn panel_part(ui: &mut Ui, first: bool, name: &str, note: &str, add: impl FnOnce(&mut Ui)) {
    if !first {
        ui.add_space(14.0);
        let line = ui.max_rect().expand2(vec2(18.0, 0.0)).x_range();
        ui.painter().hline(line, ui.cursor().top(), Stroke::new(1.0, LINE));
        ui.add_space(14.0);
    }
    ui.horizontal(|ui| {
        ui.label(text(name, theme::medium(14.0), TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(text(note, theme::number(13.0), MUTED));
        });
    });
    add(ui);
}

/// A share of the available width, from 0 to 100.
pub fn meter(ui: &mut Ui, width: f32, percent: f64, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let filled = rect.width() * (percent as f32 / 100.0).clamp(0.0, 1.0);
    ui.painter().rect_filled(rect, CornerRadius::same(3), LINE);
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
    ui.vertical_centered(|ui| {
        ui.set_max_width(ui.available_width().min(440.0));
        ui.label(text(heading, theme::semibold(20.0), TEXT));
        muted(ui, detail);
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
                    ui.label(text(format!("Showing earlier data. {error}"), theme::body(13.0), GOLD));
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
