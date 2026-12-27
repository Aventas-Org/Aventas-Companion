use aventas_core::grind::{Badge, Grind, MOST_MATCHES, Mastery, Mission, grind};
use eframe::egui::{
    Align, Align2, Color32, Frame, Layout, Margin, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};

use super::last_played;
use crate::state::{Action, Data};
use crate::theme::{self, BG, EDGE, LINE, MUTED, PANEL, SOFT, TEXT, WIN};
use crate::widgets::{Figure, display, figures, header, message, meter, muted, remote, section, skeleton, text};
use crate::{art, format};

const DAY: i64 = 86_400_000;

pub fn grind_page(ui: &mut Ui, data: &Data, now: i64, actions: &mut Vec<Action>) {
    header(ui, "The Grind", last_played(data, 1));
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
        level(ui, &found);
        missions(ui, &found.missions, week, now);
        section(ui, "Badges");
        let earned = found.badges.iter().filter(|b| b.tier > 0).count();
        muted(ui, format!("{earned} of {} earned.", found.badges.len()));
        ui.add_space(4.0);
        grid(ui, &found.badges, 250.0, 104.0, badge);
        section(ui, "Agent mastery");
        let roles: Vec<_> = found
            .roles
            .iter()
            .filter(|r| r.games > 0)
            .map(|r| format!("{} {} of {} won", r.role.label(), r.wins, r.games))
            .collect();
        muted(ui, format!("By role: {}.", roles.join(", ")));
        ui.add_space(4.0);
        grid(ui, &found.agents, 300.0, 84.0, mastery);
    });
}

fn level(ui: &mut Ui, found: &Grind) {
    let accent = theme::accent(ui.ctx());
    ui.label(display(format!("Level {}", found.level.level), 64.0));
    let percent = f64::from(found.level.into) / f64::from(found.level.needed) * 100.0;
    meter(ui, ui.available_width().min(520.0), percent, accent);
    let left = found.level.needed - found.level.into;
    ui.label(text(
        format!("{} XP to level {}", format::grouped(left), found.level.level + 1),
        theme::medium(15.0),
        TEXT,
    ));
    muted(ui, "You earn XP for every match, more for wins and high scores. Your level is the same on the website.");
    ui.add_space(12.0);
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

fn missions(ui: &mut Ui, missions: &[Mission], week: i64, now: i64) {
    section(ui, "This week's missions");
    let left = ((week + 7 * DAY - now) as f64 / DAY as f64).ceil().max(1.0) as i64;
    let until = if left == 1 { "New missions tomorrow.".into() } else { format!("New missions in {left} days.") };
    muted(ui, until);
    ui.add_space(4.0);
    Frame::new().fill(PANEL).corner_radius(theme::CARD).inner_margin(Margin::symmetric(20, 16)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        for (index, mission) in missions.iter().enumerate() {
            if index > 0 {
                ui.add_space(8.0);
            }
            let color = if mission.done() { WIN } else { theme::accent(ui.ctx()) };
            ui.horizontal(|ui| {
                ui.label(text(mission.title, theme::semibold(15.0), TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let words = if mission.done() {
                        format!("Done, {} XP earned", mission.xp)
                    } else {
                        format!("{} of {}, worth {} XP", mission.value, mission.target, mission.xp)
                    };
                    ui.label(text(words, theme::medium(14.0), if mission.done() { WIN } else { SOFT }));
                });
            });
            let share = f64::from(mission.value) / f64::from(mission.target) * 100.0;
            meter(ui, ui.available_width(), share, color);
        }
    });
}

/// Equal cards in as many columns as fit.
fn grid<T>(ui: &mut Ui, items: &[T], least: f32, height: f32, draw: fn(&mut Ui, Rect, &T)) {
    const GAP: f32 = 10.0;
    let width = ui.available_width();
    let across = (((width + GAP) / (least + GAP)) as usize).max(1);
    let card = vec2((width + GAP) / across as f32 - GAP, height);
    let rows = items.len().div_ceil(across) as f32;
    let (area, _) = ui.allocate_exact_size(vec2(width, rows * (height + GAP) - GAP), Sense::hover());
    for (index, item) in items.iter().enumerate() {
        let place = vec2((index % across) as f32, (index / across) as f32);
        let rect = Rect::from_min_size(area.min + place * (card + Vec2::splat(GAP)), card);
        ui.painter().rect_filled(rect, theme::CARD, PANEL);
        draw(ui, rect, item);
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

/// A medal in the badge's tier, ringed by how close the next tier is.
fn medal(ui: &Ui, center: Pos2, badge: &Badge) {
    const RING: f32 = 24.0;
    let painter = ui.painter();
    painter.circle_stroke(center, RING, Stroke::new(3.0, LINE));
    let steps = (badge.progress * 48.0).ceil() as usize;
    let ring: Vec<_> = (0..=steps)
        .map(|step| {
            let turn = (step as f64 / 48.0).min(badge.progress) * std::f64::consts::TAU;
            center + RING * vec2(turn.sin() as f32, -turn.cos() as f32)
        })
        .collect();
    painter.add(Shape::line(ring, Stroke::new(3.0, tier_color((badge.tier + 1).min(4)))));
    // Pointed like the shield on a rank emblem.
    let shield = [(-10.0, -11.0), (10.0, -11.0), (10.0, 4.0), (0.0, 13.0), (-10.0, 4.0)];
    let shield: Vec<_> = shield.iter().map(|&(x, y)| center + vec2(x, y)).collect();
    if badge.tier == 0 {
        painter.add(Shape::closed_line(shield, Stroke::new(1.5, EDGE)));
    } else {
        painter.add(Shape::convex_polygon(shield, tier_color(badge.tier), Stroke::NONE));
        painter.text(center, Align2::CENTER_CENTER, badge.tier.to_string(), theme::semibold(14.0), BG);
    }
}

fn badge(ui: &mut Ui, card: Rect, badge: &Badge) {
    medal(ui, pos2(card.left() + 42.0, card.center().y), badge);
    let words = card.with_min_x(card.left() + 82.0).shrink2(vec2(4.0, 14.0));
    let have = if badge.id == "deadeye" {
        format!("{}{}", badge.value, badge.detail)
    } else {
        format!("{} {}", format::grouped(badge.value), badge.detail)
    };
    let next =
        badge.next.map_or_else(|| "Highest tier".into(), |next| format!("Next tier at {}", format::grouped(next)));
    let tier = if badge.tier == 0 { "Not earned yet" } else { badge.tier_name() };
    lines(ui, words, badge.name, tier, if badge.tier == 0 { MUTED } else { tier_color(badge.tier) }, &have, &next);
}

fn mastery(ui: &mut Ui, card: Rect, agent: &Mastery) {
    let icon = Rect::from_min_size(card.min + vec2(14.0, 14.0), Vec2::splat(56.0));
    art::agent_icon(ui, icon, &agent.agent);
    let words = Rect::from_min_max(pos2(icon.right() + 14.0, card.top() + 14.0), card.max - vec2(16.0, 14.0));
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(words).id_salt(&agent.agent));
    ui.spacing_mut().item_spacing.y = 5.0;
    ui.horizontal(|ui| {
        ui.label(text(&agent.agent, theme::semibold(15.0), TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let words = format!("Mastery {}", agent.level);
            ui.label(text(words, theme::medium(14.0), TEXT));
        });
    });
    meter(ui, ui.available_width(), agent.progress * 100.0, theme::accent(ui.ctx()));
    let games = if agent.games == 1 { "match" } else { "matches" };
    let words = format!("{} {games}, {} won, average score {}", agent.games, agent.wins, format::int(agent.score));
    ui.label(text(words, theme::body(13.0), MUTED));
}

/// A name, its standing, and two lines about it.
fn lines(ui: &Ui, area: Rect, name: &str, tier: &str, color: Color32, have: &str, next: &str) {
    let painter = ui.painter().with_clip_rect(area.expand(4.0));
    let mut y = area.top();
    for (words, font, color, step) in [
        (name, theme::semibold(15.0), TEXT, 20.0),
        (tier, theme::medium(13.0), color, 20.0),
        (have, theme::body(13.0), SOFT, 18.0),
        (next, theme::body(13.0), MUTED, 18.0),
    ] {
        painter.text(pos2(area.left(), y), Align2::LEFT_TOP, words, font, color);
        y += step;
    }
    let response = ui.interact(area, ui.scope_id().with(name), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{name}: {tier}, {have}. {next}")));
}
