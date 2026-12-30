use aventas_core::grind::{Badge, Grind, MOST_MATCHES, Mastery, Mission, grind};
use eframe::egui::{Align2, Color32, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2};
use std::f32::consts::TAU;

use super::last_played;
use crate::state::{Action, Data};
use crate::theme::{self, BG, EDGE, MUTED, SOFT, TEXT, WIN};
use crate::widgets::{
    Figure, agent_poster, arrive, display, figures, lane, message, opening_set, paint_fitted, remote, section,
    skeleton, text,
};
use crate::{art, format, stage};

const DAY: i64 = 86_400_000;

pub fn grind_page(ui: &mut Ui, data: &Data, now: i64, actions: &mut Vec<Action>) {
    opening_set(ui, last_played(data, 1), 860.0);
    remote(ui, &data.matches, actions, |ui, list, actions| {
        if list.total == 0 {
            message(
                ui,
                "No matches yet",
                "Every match you finish earns XP. Play one and your level starts here.",
                |_| {},
            );
            return;
        }
        // A level worked out from half the matches would be wrong.
        if data.matches.error.is_none() && list.items.len() < list.total.min(MOST_MATCHES) {
            if !data.matches.loading {
                actions.push(Action::LoadOlderMatches);
            }
            skeleton(ui);
            return;
        }
        let week = format::week_start(now, 0);
        let found = grind(&list.items, now, week, format::day_number);
        lane(ui, |ui| {
            level(ui, &found);
            missions(ui, &found.missions, week, now);
        });
        section(ui, "Badges");
        let earned = found.badges.iter().filter(|b| b.tier > 0).count();
        ui.label(text(format!("{earned} of {} earned.", found.badges.len()), theme::body(14.0), SOFT));
        ui.add_space(12.0);
        grid(ui, &found.badges, 176.0, 226.0, badge);
        section(ui, "Agent mastery");
        let roles: Vec<_> = found
            .roles
            .iter()
            .filter(|r| r.games > 0)
            .map(|r| format!("{} {} of {} won", r.role.label(), r.wins, r.games))
            .collect();
        ui.label(text(format!("By role: {}.", roles.join(", ")), theme::body(14.0), SOFT));
        ui.add_space(12.0);
        grid(ui, &found.agents, 176.0, 250.0, mastery);
    });
}

/// The level inside its own ring of XP.
fn level(ui: &mut Ui, found: &Grind) {
    const RING: f32 = 122.0;
    let light = stage::light(ui);
    let along = found.level.into as f32 / found.level.needed.max(1) as f32;
    let left = found.level.needed - found.level.into;
    let next = format!("{} XP to level {}", format::grouped(left), found.level.level + 1);
    ui.horizontal(|ui| {
        let (area, response) = ui.allocate_exact_size(Vec2::splat(2.0 * RING + 20.0), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("Level {}", found.level.level)));
        let middle = area.center();
        stage::glow(ui, middle, Vec2::splat(RING * 1.5), light, 0.35);
        ui.painter().circle_filled(middle, RING, BG.gamma_multiply(0.55));
        ui.painter().circle_stroke(middle, RING, Stroke::new(12.0, Color32::from_white_alpha(30)));
        let end = arc(ui, middle, RING, along * arrive(ui, "level", 0.9), Stroke::new(12.0, light));
        stage::glow(ui, end, Vec2::splat(34.0), light, 0.9);
        ui.painter().circle_filled(end, 6.0, TEXT);
        let number = found.level.level.to_string();
        let at = middle + vec2(0.0, 8.0);
        paint_fitted(ui, at, Align2::CENTER_CENTER, &number, 132.0, RING * 1.55, TEXT);
        let above = middle - vec2(0.0, 64.0);
        ui.painter().text(above, Align2::CENTER_CENTER, "Level", theme::semibold(16.0), SOFT);
        ui.add_space(20.0);
        ui.vertical(|ui| {
            ui.add_space(46.0);
            ui.label(display(next, (ui.available_width() * 0.085).clamp(22.0, 34.0)));
            ui.label(text(
                "You earn XP for every match, more for wins and high scores. Your level is the same on the website.",
                theme::body(14.0),
                SOFT,
            ));
        });
    });
    ui.add_space(14.0);
    let days = |n: u32| format!("{n} {}", if n == 1 { "day" } else { "days" });
    figures(
        ui,
        &[
            Figure::new("Total XP", format::grouped(found.total_xp)),
            Figure::new("Matches", format::grouped(found.matches as u32)),
            Figure::new("Wins in a row", found.win_streak.to_string()),
            Figure::new("Playing streak", days(found.day_streak)),
        ],
    );
}

/// Part of a circle from the top, clockwise. Returns where it ends.
fn arc(ui: &Ui, middle: Pos2, radius: f32, share: f32, line: Stroke) -> Pos2 {
    let steps = ((share * 96.0).ceil() as usize).max(1);
    let points: Vec<_> = (0..=steps)
        .map(|step| {
            let turn = share * step as f32 / steps as f32 * TAU;
            middle + radius * vec2(turn.sin(), -turn.cos())
        })
        .collect();
    let end = points[points.len() - 1];
    ui.painter().add(Shape::line(points, line));
    end
}

fn missions(ui: &mut Ui, missions: &[Mission], week: i64, now: i64) {
    section(ui, "This week's missions");
    let left = ((week + 7 * DAY - now) as f64 / DAY as f64).ceil().max(1.0) as i64;
    let until = if left == 1 { "New missions tomorrow.".into() } else { format!("New missions in {left} days.") };
    ui.label(text(until, theme::body(14.0), SOFT));
    ui.spacing_mut().item_spacing.y = 0.0;
    for mission in missions {
        let color = if mission.done() { WIN } else { stage::light(ui) };
        let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 78.0), Sense::hover());
        let share = (mission.value as f32 / mission.target.max(1) as f32).min(1.0);
        let state =
            if mission.done() { format!("Done, {} XP earned", mission.xp) } else { format!("Worth {} XP", mission.xp) };
        response.widget_info(|| {
            let words = format!("{}: {} of {}. {state}", mission.title, mission.value, mission.target);
            WidgetInfo::labeled(Role::Label, true, words)
        });
        let count = mission.value.min(mission.target).to_string();
        let y = row.center().y - 4.0;
        let ink = if mission.done() { WIN } else { TEXT };
        let count = paint_fitted(ui, pos2(row.left() + 58.0, y), Align2::RIGHT_CENTER, &count, 42.0, 58.0, ink);
        let painter = ui.painter();
        let of = format!("of {}", mission.target);
        painter.text(count.right_bottom() + vec2(7.0, -8.0), Align2::LEFT_BOTTOM, of, theme::body(14.0), SOFT);
        painter.text(pos2(row.left() + 122.0, y), Align2::LEFT_CENTER, mission.title, theme::semibold(16.0), TEXT);
        painter.text(pos2(row.right(), y), Align2::RIGHT_CENTER, state, theme::body(14.0), ink);
        let track = Rect::from_min_max(pos2(row.left(), row.bottom() - 6.0), pos2(row.right(), row.bottom() - 2.0));
        painter.rect_filled(track, 2, Color32::from_white_alpha(28));
        painter.rect_filled(track.with_max_x(track.left() + track.width() * share), 2, color);
    }
}

/// Equal places in as many columns as fit.
fn grid<T>(ui: &mut Ui, items: &[T], least: f32, height: f32, draw: fn(&mut Ui, Rect, &T)) {
    const GAP: f32 = 12.0;
    let width = ui.available_width();
    let across = (((width + GAP) / (least + GAP)) as usize).max(1);
    let card = vec2((width + GAP) / across as f32 - GAP, height);
    let rows = items.len().div_ceil(across) as f32;
    let (area, _) = ui.allocate_exact_size(vec2(width, rows * (height + GAP) - GAP), Sense::hover());
    for (index, item) in items.iter().enumerate() {
        let place = vec2((index % across) as f32, (index / across) as f32);
        let rect = Rect::from_min_size(area.min + place * (card + Vec2::splat(GAP)), card);
        if ui.is_rect_visible(rect) {
            draw(ui, rect, item);
        }
    }
}

fn tier_color(tier: usize) -> Color32 {
    match tier {
        0 => EDGE,
        1 => Color32::from_rgb(0xC8, 0x87, 0x5A),
        2 => Color32::from_rgb(0xB9, 0xC3, 0xCE),
        3 => Color32::from_rgb(0xE7, 0xC3, 0x5A),
        _ => Color32::from_rgb(0xFB, 0x71, 0x85),
    }
}

/// A cut stone in the badge's tier, ringed by how close the next one is. Its
/// facets catch the light as the pointer moves.
fn stone(ui: &Ui, middle: Pos2, badge: &Badge, near: f32) {
    const RING: f32 = 58.0;
    const SIDES: usize = 6;
    let color = tier_color(badge.tier);
    let earned = badge.tier > 0;
    if earned {
        stage::glow(ui, middle, Vec2::splat(92.0), color, 0.3 + 0.3 * near);
    }
    ui.painter().circle_stroke(middle, RING, Stroke::new(3.0, Color32::from_white_alpha(30)));
    if badge.progress > 0.0 {
        arc(ui, middle, RING, badge.progress as f32, Stroke::new(3.0, tier_color((badge.tier + 1).min(4))));
    }
    let sway = stage::sway(ui);
    let lamp = -TAU / 8.0 * 3.0 + sway.x * 1.6 + near * 0.9;
    let corner = |radius: f32, side: usize| {
        let turn = TAU * side as f32 / SIDES as f32 - TAU / 4.0;
        middle + radius * vec2(turn.cos(), turn.sin())
    };
    let (outer, inner) = (42.0 + 3.0 * near, 25.0 + 2.0 * near);
    for side in 0..SIDES {
        let facing = TAU * (side as f32 + 0.5) / SIDES as f32 - TAU / 4.0;
        let light = 0.5 + 0.5 * (facing - lamp).cos();
        let fill = if earned {
            BG.lerp_to_gamma(color, 0.35 + 0.5 * light).lerp_to_gamma(Color32::WHITE, 0.45 * light.powi(4))
        } else {
            Color32::from_white_alpha(8 + (16.0 * light) as u8)
        };
        let next = (side + 1) % SIDES;
        let face = vec![corner(outer, side), corner(outer, next), corner(inner, next), corner(inner, side)];
        let edge = Stroke::new(1.0, if earned { BG.gamma_multiply(0.5) } else { Color32::from_white_alpha(40) });
        ui.painter().add(Shape::convex_polygon(face, fill, edge));
    }
    let table: Vec<_> = (0..SIDES).map(|side| corner(inner, side)).collect();
    if earned {
        let fill = color.lerp_to_gamma(Color32::WHITE, 0.18 + 0.2 * near);
        ui.painter().add(Shape::convex_polygon(table, fill, Stroke::NONE));
        paint_fitted(ui, middle, Align2::CENTER_CENTER, &badge.tier.to_string(), 28.0, 40.0, BG);
    } else {
        ui.painter().add(Shape::closed_line(table, Stroke::new(1.0, Color32::from_white_alpha(40))));
    }
}

fn badge(ui: &mut Ui, place: Rect, badge: &Badge) {
    let have = if badge.id == "deadeye" {
        format!("{}{}", badge.value, badge.detail)
    } else {
        format!("{} {}", format::grouped(badge.value), badge.detail)
    };
    let next =
        badge.next.map_or_else(|| "Highest tier".into(), |next| format!("Next tier at {}", format::grouped(next)));
    let tier = if badge.tier == 0 { "Not earned yet" } else { badge.tier_name() };
    let response = ui.interact(place, ui.scope_id().with(badge.id), Sense::hover());
    let near = ui.ctx().animate_bool_responsive(response.id, response.hovered());
    stone(ui, pos2(place.center().x, place.top() + 66.0), badge, near);
    let painter = ui.painter().with_clip_rect(place.expand(6.0));
    let mut y = place.top() + 136.0;
    let color = if badge.tier == 0 { MUTED } else { tier_color(badge.tier) };
    for (words, font, ink, step) in [
        (badge.name, theme::semibold(16.0), TEXT, 22.0),
        (tier, theme::medium(14.0), color, 21.0),
        (have.as_str(), theme::body(13.0), SOFT, 18.0),
        (next.as_str(), theme::body(13.0), MUTED, 18.0),
    ] {
        painter.text(pos2(place.center().x, y), Align2::CENTER_TOP, words, font, ink);
        y += step;
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{}: {tier}, {have}. {next}", badge.name)));
}

fn mastery(ui: &mut Ui, place: Rect, agent: &Mastery) {
    let response = ui.interact(place, ui.scope_id().with(("mastery", &agent.agent)), Sense::hover());
    let near = ui.ctx().animate_bool_responsive(response.id, response.hovered());
    agent_poster(ui, place, &agent.agent, near);
    let games = if agent.games == 1 { "match" } else { "matches" };
    let words = format!("{} {games}, {} won", agent.games, agent.wins);
    let left = place.left() + 16.0;
    let track =
        Rect::from_min_max(pos2(left, place.bottom() - 18.0), pos2(place.right() - 16.0, place.bottom() - 14.0));
    let light = art::agent_light(ui, &agent.agent);
    let painter = ui.painter();
    painter.rect_filled(track, 2, Color32::from_white_alpha(40));
    painter.rect_filled(track.with_max_x(track.left() + track.width() * agent.progress as f32), 2, light);
    let line = painter.text(track.left_top() - vec2(0.0, 8.0), Align2::LEFT_BOTTOM, &words, theme::body(13.0), SOFT);
    let at = line.left_top() - vec2(0.0, 1.0);
    let room = place.width() - 74.0;
    paint_fitted(ui, at, Align2::LEFT_BOTTOM, &agent.agent, 25.0, room, TEXT);
    let level = pos2(place.right() - 16.0, line.top() + 3.0);
    paint_fitted(ui, level, Align2::RIGHT_BOTTOM, &agent.level.to_string(), 44.0, 48.0, light);
    let spoken =
        format!("{}: mastery {}, {words}, average score {}", agent.agent, agent.level, format::int(agent.score));
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    response.on_hover_text(format!("Mastery {}, average score {}", agent.level, format::int(agent.score)));
}
