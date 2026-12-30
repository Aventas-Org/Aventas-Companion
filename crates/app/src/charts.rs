//! The two charts this data earns: RR match by match, and rank over time.

use aventas_core::model::{Match, RankSnapshot};
use aventas_core::rank::{self, TIER_POINTS, TIERS, ladder};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, Mesh, Rect, Role, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2,
};

use crate::foil::Finish;
use crate::theme::{self, BG, EDGE, HOVER, LOSS, MUTED, SOFT, TEXT, WIN};
use crate::widgets::{arrive, focus_ring, muted, paint_fitted, rr, text};
use crate::{art, format, stage};

/// One bar per ranked match, oldest to newest: RR won rises from the line, RR
/// lost hangs below it. Returns a clicked match id.
pub fn rr_by_match(ui: &mut Ui, newest_first: &[Match], height: f32, now: i64) -> Option<String> {
    let mut clicked = None;
    let worth = |m: &Match| m.rr_change.unwrap_or(0);
    let (won, lost) = newest_first.iter().map(worth).fold((0, 0), |(w, l), rr| (w + rr.max(0), l - rr.min(0)));
    muted(ui, format!("{won} RR won and {lost} lost over {} ranked matches", newest_first.len()));
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let mid = area.center().y;
    let reach = height / 2.0 - 22.0;
    let grown = arrive(ui, ("rr", newest_first.len()), 0.45);
    let peak = newest_first.iter().map(|m| worth(m).abs()).max().unwrap_or(0).max(1) as f32;
    let slot = (area.width() / newest_first.len().max(1) as f32).min(72.0);
    let worths: Vec<_> = newest_first.iter().rev().map(worth).collect();
    let best = (0..worths.len()).max_by_key(|i| worths[*i]).unwrap_or(0);
    let worst = (0..worths.len()).min_by_key(|i| worths[*i]).unwrap_or(0);
    for (index, game) in newest_first.iter().rev().enumerate() {
        let lane = Rect::from_min_size(pos2(area.left() + slot * index as f32, area.top()), vec2(slot, height));
        let response = ui.interact(lane, ui.scope_id().with(("rr", &game.id)), Sense::click());
        if response.hovered() || response.has_focus() {
            ui.painter().rect_filled(lane, CornerRadius::same(6), HOVER);
        }
        let points = worth(game);
        let length = points.abs() as f32 / peak * reach * grown;
        let half = (slot * 0.34).clamp(1.5, 12.0);
        let (end, corners, color, label) = if points < 0 {
            (mid + length, CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 }, LOSS, Align2::CENTER_TOP)
        } else {
            (mid - length, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, WIN, Align2::CENTER_BOTTOM)
        };
        let x = lane.center().x;
        ui.painter().rect_filled(Rect::from_two_pos(pos2(x - half, mid), pos2(x + half, end)), corners, color);
        // Wide bars have room to say what they are worth; otherwise the best
        // and worst give the scale.
        if slot >= 34.0 || index == best || index == worst {
            let words = format::signed(f64::from(points), 0, "").unwrap_or_else(|| "0".into());
            let gap = if points < 0 { 4.0 } else { -4.0 };
            ui.painter().text(pos2(x, end + gap), label, words, theme::number(12.0), SOFT);
        }
        let heading = format!("{} {}, {}", format::result(game.result), format::score(game), rr(game).0);
        response.widget_info(|| {
            let words = format!("{heading} on {} as {}", game.map, game.agent);
            WidgetInfo::labeled(Role::Button, true, words)
        });
        focus_ring(ui, &response);
        if response.clicked() {
            clicked = Some(game.id.clone());
        }
        response.on_hover_cursor(CursorIcon::PointingHand).on_hover_ui(|ui| {
            ui.label(text(heading, theme::semibold(14.0), TEXT));
            ui.label(format!("{} as {}", game.map, game.agent));
            let score = format::int(game.acs);
            ui.label(format!("{}/{}/{}, combat score {score}", game.kills, game.deaths, game.assists));
            ui.label(text(format::day(game.played_at, now), theme::body(13.0), MUTED));
        });
    }
    ui.painter().hline(area.x_range(), mid, Stroke::new(1.0, EDGE));
    clicked
}

/// The part of `history` from the last three months, or all of it when that
/// leaves too little to draw.
pub fn lately(history: &[RankSnapshot], now: i64) -> &[RankSnapshot] {
    const SPAN: i64 = 92 * 86_400_000;
    let start = history.partition_point(|s| s.at < now - SPAN);
    if history.len() - start < 3 { history } else { &history[start..] }
}

/// Rank over time as a ridge across the whole of `area`: the higher it stands,
/// the higher the rank, and each rank lights its own height.
pub fn ridge(ui: &mut Ui, area: Rect, history: &[RankSnapshot]) {
    let points: Vec<(f64, f64, &RankSnapshot)> =
        history.iter().filter_map(|s| Some((s.at as f64, ladder(&s.rank)?, s))).collect();
    let response = ui.interact(area, ui.scope_id().with("ridge"), Sense::hover());
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return };
    let spoken = format!("Rank history from {} to {}", rank::label(&first.2.rank), rank::label(&last.2.rank));
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &spoken));

    let low = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let high = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    // The valley floor sits a little under the lowest point, on a whole division.
    let (low, high) = (((low - 40.0) / 100.0).floor() * 100.0, ((high + 15.0) / 100.0).ceil() * 100.0);
    let plot = Rect::from_min_max(area.min + vec2(0.0, 64.0), area.max - vec2(178.0, 30.0));
    let span = (last.0 - first.0).max(1.0);
    let height = |y: f64| plot.bottom() - ((y - low) / (high - low)) as f32 * plot.height();
    let at = |x: f64, y: f64| pos2(plot.left() + ((x - first.0) / span) as f32 * plot.width(), height(y));
    let painter = ui.painter().clone();
    let light = |points: f64| Finish::of(&rank::at(points.max(0.0))).color;

    let line: Vec<_> = points.iter().map(|p| at(p.0, p.1)).collect();
    let grown = arrive(ui, ("ridge", history.len()), 0.9);
    let seen = area.with_max_x(area.left() + (plot.width() + 12.0) * grown + (area.width() - plot.width()) * grown);
    let ink = painter.with_clip_rect(seen.expand2(vec2(0.0, 40.0)).intersect(painter.clip_rect()));

    // The ground under the ridge, lit by the rank it reaches and dark below.
    let mut ground = Mesh::default();
    const BANDS: u32 = 40;
    let steps = 220_u32;
    let ridge_at = |x: f32| {
        let after = line.partition_point(|p| p.x < x).clamp(1, line.len() - 1);
        let (a, b) = (line[after - 1], line[after]);
        let t = if b.x > a.x { ((x - a.x) / (b.x - a.x)).clamp(0.0, 1.0) } else { 1.0 };
        egui::lerp(a.y..=b.y, t)
    };
    if line.len() > 1 {
        for step in 0..=steps {
            let x = egui::lerp(plot.x_range(), step as f32 / steps as f32);
            let top = ridge_at(x);
            for band in 0..=BANDS {
                let t = band as f32 / BANDS as f32;
                // Level bands, cut off where they would rise above the ridge.
                let y = egui::lerp(plot.top()..=area.bottom(), t).max(top);
                let value = low + f64::from((plot.bottom() - y) / plot.height()) * (high - low);
                // Brightest at the top of the climb, wherever the ridge runs.
                let rise = ((area.bottom() - y) / (area.bottom() - plot.top())).clamp(0.0, 1.0);
                let fade = 0.56 * rise.powf(1.3);
                ground.colored_vertex(pos2(x, y), light(value).gamma_multiply(fade));
                if step > 0 && band > 0 {
                    let i = step * (BANDS + 1) + band;
                    let back = i - BANDS - 1;
                    ground.add_triangle(back - 1, back, i);
                    ground.add_triangle(back - 1, i - 1, i);
                }
            }
        }
        ink.add(Shape::mesh(ground));
    }

    // Name every division while they have room, then only the tiers.
    let step = if (high - low) / 100.0 * 34.0 <= f64::from(plot.height()) { 100.0 } else { TIER_POINTS };
    let mut base = (low / step).ceil() * step;
    while base < high && base < TIERS.len() as f64 * TIER_POINTS {
        let y = height(base);
        painter.hline(area.x_range(), y, Stroke::new(1.0, Color32::from_white_alpha(20)));
        let named = rank::at(base);
        let words = if step == TIER_POINTS { named.tier } else { rank::label(&named) };
        let near_end = (y - line[line.len() - 1].y).abs() < 48.0 && y > line[line.len() - 1].y - 20.0;
        if !near_end {
            let place = pos2(area.right() - 4.0, y - 4.0);
            painter.text(place, Align2::RIGHT_BOTTOM, words, theme::body(13.0), light(base + 1.0));
        }
        base += step;
    }
    for (snapshot, x, align) in
        [(first.2, plot.left(), Align2::LEFT_BOTTOM), (last.2, plot.right(), Align2::RIGHT_BOTTOM)]
    {
        painter.text(pos2(x, area.bottom()), align, format::month(snapshot.at), theme::body(13.0), SOFT);
    }
    for pair in line.windows(2) {
        ink.line_segment([pair[0], pair[1]], Stroke::new(3.0, TEXT));
    }
    for spot in &line {
        ink.circle_filled(*spot, 3.5, TEXT);
    }
    let top = (0..points.len()).max_by(|a, b| points[*a].1.total_cmp(&points[*b].1)).unwrap_or(0);
    if top + 1 < points.len() {
        // A flag on the summit.
        let label = format!("Highest, {}, {} RR", rank::label(&points[top].2.rank), points[top].2.rank.rr);
        let room = painter.layout_no_wrap(label.clone(), theme::semibold(14.0), TEXT).size().x + 44.0;
        let pole = line[top] - vec2(0.0, 30.0);
        ink.line_segment([line[top], pole], Stroke::new(1.5, TEXT));
        let left = (pole.x - 14.0).min(area.right() - room).max(area.left());
        let emblem = Rect::from_center_size(pos2(left + 16.0, pole.y - 16.0), vec2(32.0, 32.0));
        let shift = if art::rank_emblem(ui, emblem, &points[top].2.rank) { 42.0 } else { 0.0 };
        ink.text(pos2(left + shift, pole.y - 16.0), Align2::LEFT_CENTER, label, theme::semibold(14.0), TEXT);
    }
    let end = line[line.len() - 1];
    stage::glow(ui, end, vec2(70.0, 70.0), light(last.1), 0.8 * grown);
    ink.circle(end, 7.0, TEXT, Stroke::new(3.0, BG));
    let beside = end + vec2(22.0, 2.0);
    paint_fitted(ui, beside, Align2::LEFT_BOTTOM, &rank::label(&last.2.rank), 24.0, 150.0, TEXT);
    let now = format!("{} RR now", last.2.rank.rr);
    painter.text(beside + vec2(0.0, 2.0), Align2::LEFT_TOP, now, theme::body(14.0), SOFT);

    if let Some(pointer) = response.hover_pos() {
        let nearest =
            line.iter().enumerate().min_by(|a, b| (a.1.x - pointer.x).abs().total_cmp(&(b.1.x - pointer.x).abs()));
        if let Some((index, position)) = nearest {
            let snapshot = points[index].2;
            painter.vline(position.x, position.y..=plot.bottom(), Stroke::new(1.0, TEXT.gamma_multiply(0.5)));
            painter.circle(*position, 7.0, TEXT, Stroke::new(3.0, BG));
            egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), response.id, egui::PopupAnchor::Pointer).show(
                |ui| {
                    ui.label(text(
                        format!("{}, {} RR", rank::label(&snapshot.rank), snapshot.rank.rr),
                        theme::semibold(14.0),
                        TEXT,
                    ));
                    if index > 0 {
                        let (change, color) = match points[index].1 - points[index - 1].1 {
                            c if c < 0.0 => (c, LOSS),
                            c => (c, WIN),
                        };
                        if let Some(words) = format::signed(change, 0, " RR since the point before") {
                            ui.label(text(words, theme::body(13.0), color));
                        }
                    }
                    ui.label(text(format::full_date(snapshot.at), theme::body(13.0), MUTED));
                },
            );
        }
    }
}
