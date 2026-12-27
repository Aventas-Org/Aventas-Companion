//! The two charts this data earns: match-by-match form, and rank over time.

use aventas_core::model::{Match, MatchResult, RankRef, RankSnapshot};
use aventas_core::rank::{self, TIER_POINTS, TIERS, ladder};
use eframe::egui::{self, Align2, CornerRadius, CursorIcon, Rect, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};

use crate::art;
use crate::format;
use crate::theme::{self, BG, EDGE, GOLD, LINE, LOSS, MUTED, PANEL, TEXT, WIN};
use crate::widgets::{arrive, focus_ring, result_color, text};

fn legend(ui: &mut Ui, note: &str) {
    ui.horizontal(|ui| {
        for (color, label) in [(WIN, "Win"), (LOSS, "Loss")] {
            let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(2), color);
            ui.label(text(label, theme::body(13.0), MUTED));
            ui.add_space(6.0);
        }
        ui.label(text(note, theme::body(13.0), MUTED));
    });
}

/// One bar per match, oldest to newest. Wins rise from the line and losses
/// hang below it; length is combat score. Returns a clicked match id.
pub fn form(ui: &mut Ui, newest_first: &[Match], height: f32, now: i64) -> Option<String> {
    let mut clicked = None;
    legend(ui, "Bar length is combat score");
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let mid = area.center().y;
    let reach = height / 2.0 - 4.0;
    let grown = arrive(ui, ("form", newest_first.len()), 0.45);
    let peak = newest_first.iter().map(|m| m.acs).fold(1.0, f64::max);
    ui.painter().hline(area.x_range(), mid, Stroke::new(1.0, EDGE));
    let slot = (area.width() / newest_first.len().max(1) as f32).min(56.0);
    let start = area.right() - slot * newest_first.len() as f32;
    for (index, game) in newest_first.iter().rev().enumerate() {
        let lane = Rect::from_min_size(pos2(start + slot * index as f32, area.top()), vec2(slot, height));
        let response = ui.interact(lane, ui.scope_id().with(("form", &game.id)), Sense::click());
        let length = (game.acs / peak) as f32 * reach * grown;
        let half = (slot * 0.36).clamp(1.5, 12.0);
        let (top, bottom, corners) = match game.result {
            MatchResult::Victory => (mid - length, mid - 1.0, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }),
            MatchResult::Defeat => (mid + 1.0, mid + length, CornerRadius { nw: 0, ne: 0, sw: 3, se: 3 }),
            MatchResult::Other => (mid - 6.0, mid + 6.0, CornerRadius::same(3)),
        };
        let hot = response.hovered() || response.has_focus();
        if hot {
            ui.painter().rect_filled(lane, CornerRadius::same(4), PANEL);
        }
        let bar = Rect::from_min_max(pos2(lane.center().x - half, top), pos2(lane.center().x + half, bottom));
        ui.painter().rect_filled(bar, corners, result_color(game.result));
        let summary = format!(
            "{} {} on {} as {}, combat score {}",
            format::result(game.result),
            format::score(game),
            game.map,
            game.agent,
            format::int(game.acs)
        );
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &summary));
        focus_ring(ui, &response);
        if response.clicked() {
            clicked = Some(game.id.clone());
        }
        response.on_hover_cursor(CursorIcon::PointingHand).on_hover_ui(|ui| {
            ui.label(text(
                format!("{} {}", format::result(game.result), format::score(game)),
                theme::semibold(14.0),
                TEXT,
            ));
            ui.label(format!("{} as {}", game.map, game.agent));
            ui.label(format!(
                "{}/{}/{}, combat score {}",
                game.kills,
                game.deaths,
                game.assists,
                format::int(game.acs)
            ));
            ui.label(text(format::day(game.played_at, now), theme::body(13.0), MUTED));
        });
    }
    clicked
}

/// Rank over time on one continuous ladder, with tiers as gridlines.
pub fn rank_history(ui: &mut Ui, history: &[RankSnapshot], height: f32) {
    let points: Vec<(f64, f64, &RankSnapshot)> =
        history.iter().filter_map(|s| Some((s.at as f64, ladder(&s.rank)?, s))).collect();
    let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return };
    let spoken = format!("Rank history from {} to {}", rank::label(&first.2.rank), rank::label(&last.2.rank));
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &spoken));

    let low = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let high = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    let (low, high) = (low - 60.0, high + 60.0);
    let plot = Rect::from_min_max(area.min + vec2(112.0, 8.0), area.max - vec2(144.0, 28.0));
    let span = (last.0 - first.0).max(1.0);
    let at = |x: f64, y: f64| {
        pos2(
            plot.left() + ((x - first.0) / span) as f32 * plot.width(),
            plot.bottom() - ((y - low) / (high - low)) as f32 * plot.height(),
        )
    };
    let painter = ui.painter();
    for (index, tier) in TIERS.iter().enumerate() {
        let base = index as f64 * TIER_POINTS;
        if base >= low && base <= high {
            let y = at(first.0, base).y;
            painter.hline(plot.x_range(), y, Stroke::new(1.0, LINE));
        }
        // Name the band at its visible middle.
        let (from, to) = (base.max(low), (base + TIER_POINTS).min(high));
        if to - from > 70.0 {
            let y = at(first.0, f64::midpoint(from, to)).y;
            let emblem = Rect::from_center_size(pos2(area.left() + 11.0, y), vec2(22.0, 22.0));
            let middle = RankRef { tier: (*tier).into(), division: 2, rr: 0 };
            let indent = if art::rank_emblem(ui, emblem, &middle) { 28.0 } else { 0.0 };
            painter.text(pos2(area.left() + indent, y), Align2::LEFT_CENTER, tier, theme::body(13.0), MUTED);
        }
    }
    for (snapshot, x, align) in
        [(first.2, plot.left(), Align2::LEFT_BOTTOM), (last.2, plot.right(), Align2::RIGHT_BOTTOM)]
    {
        painter.text(pos2(x, area.bottom()), align, format::month(snapshot.at), theme::body(13.0), MUTED);
    }
    let line: Vec<_> = points.iter().map(|p| at(p.0, p.1)).collect();
    painter.line(line.clone(), Stroke::new(2.0, GOLD));
    let end = line[line.len() - 1];
    painter.circle(end, 5.0, GOLD, Stroke::new(2.0, BG));
    let emblem = Rect::from_center_size(end + vec2(32.0, 0.0), vec2(40.0, 40.0));
    let indent = if art::rank_emblem(ui, emblem, &last.2.rank) { 60.0 } else { 12.0 };
    painter.text(end + vec2(indent, -8.0), Align2::LEFT_CENTER, rank::label(&last.2.rank), theme::semibold(13.0), TEXT);
    painter.text(
        end + vec2(indent, 9.0),
        Align2::LEFT_CENTER,
        format!("{} RR", last.2.rank.rr),
        theme::number(13.0),
        MUTED,
    );

    if let Some(pointer) = response.hover_pos() {
        let nearest =
            line.iter().enumerate().min_by(|a, b| (a.1.x - pointer.x).abs().total_cmp(&(b.1.x - pointer.x).abs()));
        if let Some((index, position)) = nearest {
            let snapshot = points[index].2;
            painter.vline(position.x, plot.y_range(), Stroke::new(1.0, EDGE));
            painter.circle(*position, 5.0, TEXT, Stroke::new(2.0, BG));
            egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), response.id, egui::PopupAnchor::Pointer).show(
                |ui| {
                    ui.label(text(
                        format!("{}, {} RR", rank::label(&snapshot.rank), snapshot.rank.rr),
                        theme::semibold(14.0),
                        TEXT,
                    ));
                    ui.label(text(format::full_date(snapshot.at), theme::body(13.0), MUTED));
                },
            );
        }
    }
}

/// The same line without axes, for a glance. The full chart is on Progress.
pub fn rank_spark(ui: &mut Ui, history: &[RankSnapshot], height: f32) {
    let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let points: Vec<(f64, f64)> = history.iter().filter_map(|s| Some((s.at as f64, ladder(&s.rank)?))).collect();
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return };
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, "Rank over time"));
    let low = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let high = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    let plot = area.shrink2(vec2(5.0, 6.0));
    let line: Vec<_> = points
        .iter()
        .map(|p| {
            pos2(
                plot.left() + ((p.0 - first.0) / (last.0 - first.0).max(1.0)) as f32 * plot.width(),
                plot.bottom() - ((p.1 - low) / (high - low).max(1.0)) as f32 * plot.height(),
            )
        })
        .collect();
    ui.painter().hline(area.x_range(), area.bottom(), Stroke::new(1.0, EDGE));
    let end = line[line.len() - 1];
    ui.painter().line(line, Stroke::new(2.0, GOLD));
    ui.painter().circle(end, 4.0, GOLD, Stroke::new(2.0, PANEL));
}
