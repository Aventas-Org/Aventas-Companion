use aventas_core::model::{Analytics, PersonalRecord, Progress, RankSnapshot, WindowSummary};
use eframe::egui::{
    Align2, Color32, CursorIcon, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use super::last_played;
use super::overview::{insights, last_week};
use crate::state::{Action, Data, Page, View};
use crate::theme::{self, BG, LOSS, MUTED, SOFT, TEXT, WIN};
use crate::widgets::{
    PAGE_TOP, focus_ring, message, paint_fitted, period_picker, quiet, remote, secondary, section, segmented, set, text,
};
use crate::{art, charts, format, stage};

pub fn progress(ui: &mut Ui, data: &Data, view: &View, now: i64, actions: &mut Vec<Action>) {
    remote(ui, &data.progress, actions, |ui, progress, actions| {
        if progress.series.is_empty() && progress.rank_history.is_empty() {
            set(ui, last_played(data, 0));
            message(ui, "No matches yet", "Play a competitive match and your progress will start here.", |_| {});
            return;
        }
        if !progress.rank_history.is_empty() {
            let height = (ui.clip_rect().height() - PAGE_TOP - 24.0).clamp(420.0, 720.0);
            if let Some(map) = last_played(data, 0).map {
                // Far behind the ridge, like weather.
                let window = ui.clip_rect();
                let top = stage::top(ui);
                let sky = Rect::from_min_size(pos2(window.left(), top), vec2(window.width(), height));
                art::map_splash(ui, sky, map, 0.into());
                ui.painter().rect_filled(sky, 0, BG.gamma_multiply(0.86));
                art::wash_down(ui, sky.with_min_y(sky.center().y), Color32::TRANSPARENT, BG);
            }
            climb(ui, &progress.rank_history, view.whole_climb, height, now, actions);
        }
        comparison(ui, progress);
        let measured = progress.series.is_empty() || progress.series.iter().any(|m| m.rr_change.is_some());
        section(ui, if measured { "RR match by match" } else { "Period" });
        period_picker(ui, view.period, actions);
        if measured && let Some(id) = charts::rr_by_match(ui, &progress.series, 260.0, now) {
            actions.push(Action::Go(Page::Match(id)));
        }
        if let Some(found) = data.insights.data.as_ref().filter(|i| !i.insights.is_empty()) {
            section(ui, "What stands out");
            insights(ui, &found.insights[..found.insights.len().min(3)]);
            ui.add_space(8.0);
            if quiet(ui, "All insights").clicked() {
                actions.push(Action::Go(Page::Insights));
            }
        }
        ui.add_space(36.0);
        let label = if view.all_numbers { "Show less" } else { "Show personal bests, times of day and last week" };
        if secondary(ui, label).clicked() {
            actions.push(Action::ShowAllNumbers(!view.all_numbers));
        }
        if !view.all_numbers {
            return;
        }
        if let Some(analytics) = &data.analytics.data {
            records(ui, analytics, now, actions);
            hours(ui, analytics);
        }
        last_week(ui, data, now, actions);
    });
}

/// Rank over time from edge to edge of the window, with a choice between
/// lately and the whole climb.
fn climb(ui: &mut Ui, history: &[RankSnapshot], whole: bool, height: f32, now: i64, actions: &mut Vec<Action>) {
    let recent = charts::lately(history, now);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    charts::ridge(ui, area, if whole { history } else { recent });
    let head = &mut ui.new_child(UiBuilder::new().max_rect(area.with_max_y(area.top() + 44.0)));
    head.horizontal(|ui| {
        ui.label(crate::widgets::display("Rank over time", 28.0));
        if recent.len() < history.len() {
            ui.add_space(8.0);
            if let Some(whole) = segmented(ui, whole, &[(false, "3 months"), (true, "Everything")]) {
                actions.push(Action::ShowWholeClimb(whole));
            }
        }
    });
}

type Metric = (&'static str, fn(&WindowSummary) -> f64, fn(f64) -> String, usize, &'static str);

/// Now in large type, with what it was above it.
fn comparison(ui: &mut Ui, progress: &Progress) {
    let (now, before) = (&progress.comparison.current, &progress.comparison.previous);
    if now.games == 0 || before.games == 0 {
        return;
    }
    section(ui, "Your last 10 matches, against the 10 before");
    let metrics: [Metric; 3] = [
        ("Matches won", |w| w.win_rate, format::percent, 0, " pts"),
        ("Kills per death", |w| w.kd, format::ratio, 2, ""),
        ("Headshots", |w| w.headshot_percent, format::percent, 0, " pts"),
    ];
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 122.0), Sense::hover());
    let width = (area.width() / metrics.len() as f32).min(320.0);
    for (index, (name, value, show, decimals, unit)) in metrics.into_iter().enumerate() {
        let (a, b) = (value(now), value(before));
        let cell = Rect::from_min_size(area.min + vec2(width * index as f32, 0.0), vec2(width, area.height()));
        let change = format::signed(a - b, decimals, unit);
        let color = match &change {
            None => MUTED,
            Some(_) if a > b => WIN,
            Some(_) => LOSS,
        };
        let change = change.unwrap_or_else(|| "No change".into());
        let base = pos2(cell.left(), cell.top() + 60.0);
        paint_fitted(ui, base, Align2::LEFT_BOTTOM, &show(a), 60.0, width - 20.0, TEXT);
        let painter = ui.painter();
        painter.text(base + vec2(0.0, 4.0), Align2::LEFT_TOP, name, theme::body(14.0), SOFT);
        let word = painter.text(base + vec2(0.0, 28.0), Align2::LEFT_TOP, &change, theme::semibold(14.0), color);
        let was = format!("from {}", show(b));
        painter.text(word.right_top() + vec2(7.0, 0.0), Align2::LEFT_TOP, was, theme::body(14.0), MUTED);
        let spoken = format!("{name}: {}, {change} from {}", show(a), show(b));
        ui.interact(cell, ui.scope_id().with(("change", index)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    }
}

/// The best of everything, each before the map it happened on.
fn records(ui: &mut Ui, analytics: &Analytics, now: i64, actions: &mut Vec<Action>) {
    if analytics.records.is_empty() {
        return;
    }
    section(ui, "Personal bests");
    const GAP: f32 = 12.0;
    let width = ui.available_width();
    let across = (((width + GAP) / (250.0 + GAP)) as usize).max(1);
    let size = vec2((width + GAP) / across as f32 - GAP, 148.0);
    let rows = analytics.records.len().div_ceil(across) as f32;
    let (area, _) = ui.allocate_exact_size(vec2(width, rows * (size.y + GAP) - GAP), Sense::hover());
    for (index, record) in analytics.records.iter().enumerate() {
        let place = vec2((index % across) as f32, (index / across) as f32);
        let rect = Rect::from_min_size(area.min + place * (size + Vec2::splat(GAP)), size);
        if best(ui, rect, record, now) {
            actions.push(Action::Go(Page::Match(record.match_id.clone())));
        }
    }
}

fn best(ui: &mut Ui, rect: Rect, record: &PersonalRecord, now: i64) -> bool {
    let value = match record.format.as_str() {
        "percent" => format::percent(record.value),
        "decimal" => format::ratio(record.value),
        _ => format::int(record.value),
    };
    let response = ui.interact(rect, ui.scope_id().with(("record", &record.metric)), Sense::click());
    let where_ = format!("{} on {}", record.agent, record.map);
    let when = format::date(record.played_at, now);
    response.widget_info(|| {
        let words = format!("{}: {value}, {where_}, {when}", record.metric);
        WidgetInfo::labeled(Role::Button, true, words)
    });
    if ui.is_rect_visible(rect) {
        let hot = response.hovered() || response.has_focus();
        let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot);
        art::map_splash(ui, rect, &record.map, theme::CARD);
        ui.painter().rect_filled(rect, theme::CARD, BG.gamma_multiply(0.72 - 0.12 * near));
        let light = art::agent_light(ui, &record.agent);
        let mut lit = ui.new_child(UiBuilder::new().max_rect(rect));
        lit.set_clip_rect(rect.shrink(1.0).intersect(ui.clip_rect()));
        let middle = rect.right() - 58.0;
        stage::glow(&lit, pos2(middle, rect.top() + 50.0), vec2(120.0, 110.0), light, 0.35 + 0.2 * near);
        let frame = rect.shrink(1.0).with_min_x(rect.center().x);
        art::agent_figure(ui, frame, &record.agent, middle, rect.top() + 12.0, 300.0, 1.0);
        let left = rect.left() + 18.0;
        let painter = ui.painter().clone();
        painter.text(pos2(left, rect.top() + 15.0), Align2::LEFT_TOP, &record.metric, theme::medium(14.0), TEXT);
        let base = pos2(left, rect.top() + 94.0);
        paint_fitted(ui, base, Align2::LEFT_BOTTOM, &value, 54.0, rect.width() - 130.0, TEXT);
        let foot = pos2(left, rect.bottom() - 14.0);
        let foot = painter.text(foot, Align2::LEFT_BOTTOM, when, theme::body(13.0), SOFT);
        painter.text(foot.left_top() - vec2(0.0, 1.0), Align2::LEFT_BOTTOM, where_, theme::body(13.0), SOFT);
        if hot {
            painter.rect_stroke(rect, theme::CARD, Stroke::new(1.0, TEXT), StrokeKind::Inside);
        }
    }
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// How the player does through the day, as columns under one sky.
fn hours(ui: &mut Ui, analytics: &Analytics) {
    let slots: Vec<_> = analytics.sessions.iter().filter(|s| s.games > 0).collect();
    if slots.is_empty() {
        return;
    }
    section(ui, "By time of day");
    ui.label(text("The taller the column, the higher your win rate.", theme::body(14.0), SOFT));
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 250.0), Sense::hover());
    let step = (area.width() / slots.len() as f32).min(300.0);
    for (index, slot) in slots.into_iter().enumerate() {
        let cell = Rect::from_min_size(area.min + vec2(step * index as f32, 0.0), vec2(step - 12.0, area.height()));
        let full = cell.with_max_y(cell.bottom() - 48.0);
        let top = full.bottom() - (full.height() - 44.0) * (slot.win_rate as f32 / 100.0);
        let light = stage::light(ui);
        let bar = full.with_min_y(top);
        art::wash_down(ui, bar, light.gamma_multiply(0.5), light.gamma_multiply(0.06));
        ui.painter().hline(bar.x_range(), bar.top(), Stroke::new(3.0, light));
        let share = format::percent(slot.win_rate);
        let at = pos2(bar.left() + 2.0, bar.top() - 5.0);
        paint_fitted(ui, at, Align2::LEFT_BOTTOM, &share, 38.0, step, TEXT);
        let name = format::title_case(&slot.slot);
        let at = pos2(cell.left() + 2.0, full.bottom() + 6.0);
        let word = ui.painter().text(at, Align2::LEFT_TOP, &name, theme::semibold(15.0), TEXT);
        let games = if slot.games == 1 { "1 match".into() } else { format!("{} matches", slot.games) };
        let words = format!("{games}, {} kills per death", format::ratio(slot.kd));
        ui.painter().text(word.left_bottom() + vec2(0.0, 2.0), Align2::LEFT_TOP, &words, theme::body(13.0), SOFT);
        let spoken = format!("{name}: {share} won, {words}, combat score {}", format::int(slot.acs));
        ui.interact(cell, ui.scope_id().with(("slot", index)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    }
}
