use aventas_core::goals::{Goal, Kind, WINDOW, day_streak, result_streak};
use aventas_core::model::{Match, MatchResult, RankRef};
use aventas_core::rank;
use eframe::egui::{
    Align, Align2, Color32, ComboBox, DragValue, Layout, Rect, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::last_played;
use crate::foil::Finish;
use crate::state::{Action, Data, Draft, View};
use crate::theme::{self, BG, MUTED, NOTICE, SOFT, TEXT, WIN};
use crate::widgets::{
    Figure, arrive, display, figures, lane, message, muted, primary, quiet, remote, result_color, section, set, text,
};
use crate::{art, format, stage};

const DAYS: i64 = 28;

pub fn goals(
    ui: &mut Ui,
    data: &Data,
    goals: &[Goal],
    view: &mut View,
    notice: Option<&str>,
    now: i64,
    actions: &mut Vec<Action>,
) {
    set(ui, last_played(data, 3));
    lane(ui, |ui| page(ui, data, goals, view, notice, now, actions));
}

fn page(
    ui: &mut Ui,
    data: &Data,
    goals: &[Goal],
    view: &mut View,
    notice: Option<&str>,
    now: i64,
    actions: &mut Vec<Action>,
) {
    if let Some(notice) = notice {
        ui.label(text(notice, theme::body(14.0), NOTICE));
    }
    remote(ui, &data.dashboard, actions, |ui, dashboard, actions| {
        remote(ui, &data.matches, actions, |ui, list, actions| {
            let (matches, rank) = (&list.items, &dashboard.player.current_rank);
            if Kind::Rank.measure(rank, matches).is_none() {
                message(ui, "No matches yet", "Play a competitive match, then set your first goal here.", |_| {});
                return;
            }
            for goal in goals {
                if let Some(value) = goal.kind.measure(rank, matches) {
                    card(ui, goal, value, now, actions);
                }
            }
            add(ui, goals, &mut view.goal, rank, matches, now, actions);
            streaks(ui, matches, now);
        });
    });
}

fn show(kind: Kind, value: f64) -> String {
    match kind {
        Kind::Rank => rank::label(&rank::at(value)),
        Kind::WinRate | Kind::Headshots => format::percent(value),
        Kind::Kd => format::ratio(value),
        Kind::CombatScore => format::int(value),
    }
}

/// What is left, in the unit the goal is measured in.
fn remaining(goal: &Goal, value: f64) -> String {
    let left = goal.target - value;
    match goal.kind {
        // Percentages round to whole numbers, so never say "0 to go".
        Kind::WinRate | Kind::Headshots => format!("{} points to go", left.ceil()),
        Kind::Kd => format!("{} to go", format::ratio(left.max(0.01))),
        // Whole divisions apart, which is all there is without RR.
        Kind::Rank if left % 100.0 == 0.0 => match left / 100.0 {
            1.0 => "1 rank to go".into(),
            ranks => format!("{ranks:.0} ranks to go"),
        },
        Kind::Rank => format!("{left:.0} RR to go"),
        Kind::CombatScore => format!("{} to go", left.ceil()),
    }
}

/// The target in large type, and the road to it from where the player started.
fn card(ui: &mut Ui, goal: &Goal, value: f64, now: i64, actions: &mut Vec<Action>) {
    let reached = goal.reached(value);
    let light = if reached { WIN } else { stage::light(ui) };
    ui.horizontal(|ui| {
        if goal.kind == Kind::Rank {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::hover());
            stage::glow(ui, rect.center(), Vec2::splat(74.0), Finish::of(&rank::at(goal.target)).color, 0.5);
            art::rank_emblem(ui, rect, &rank::at(goal.target));
            ui.add_space(4.0);
        }
        let target = show(goal.kind, goal.target);
        let name = match goal.kind {
            Kind::Rank => format!("Reach {target}"),
            kind => format!("{target} {}", kind.label().to_lowercase().replace("k/d", "K/D")),
        };
        ui.label(display(name, (ui.available_width() * 0.068).min(48.0)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = format!("Remove {} goal", goal.kind.label().to_lowercase().replace("k/d", "K/D"));
            if quiet(ui, "Remove").on_hover_text(label).clicked() {
                actions.push(Action::RemoveGoal(goal.kind));
            }
        });
    });
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 84.0), Sense::hover());
    let road = Rect::from_min_size(area.min + vec2(0.0, 32.0), vec2(area.width(), 10.0));
    let along = goal.progress(value).clamp(0.0, 1.0) as f32 * arrive(ui, ("goal", goal.kind.label()), 0.8);
    let here = pos2(road.left() + 9.0 + (road.width() - 18.0) * along, road.center().y);
    ui.painter().rect_filled(road, 5, Color32::from_white_alpha(30));
    ui.painter().rect_filled(road.with_max_x(here.x), 5, light);
    stage::glow(ui, here, Vec2::splat(44.0), light, 0.7);
    ui.painter().circle(here, 9.0, TEXT, Stroke::new(3.0, BG));
    // The figure rides with the marker, but never off either end.
    let words = standing(goal.kind, value);
    let half = ui.painter().layout_no_wrap(words.clone(), theme::semibold(15.0), TEXT).size().x / 2.0;
    let x = here.x.clamp(road.left() + half, road.right() - half);
    let above = pos2(x, road.top() - 8.0);
    ui.painter().text(above, Align2::CENTER_BOTTOM, words, theme::semibold(15.0), TEXT);
    let basis = match goal.kind {
        Kind::Rank => String::new(),
        _ => format!(", over your last {WINDOW} competitive matches"),
    };
    let from = format!("Started at {} on {}{basis}", standing(goal.kind, goal.start), format::date(goal.set_at, now));
    let below = road.bottom() + 10.0;
    ui.painter().text(pos2(road.left(), below), Align2::LEFT_TOP, &from, theme::body(13.0), SOFT);
    let (left, color) = if reached { ("Reached".into(), WIN) } else { (remaining(goal, value), TEXT) };
    ui.painter().text(pos2(road.right(), below), Align2::RIGHT_TOP, &left, theme::semibold(14.0), color);
    let spoken = format!("Now {}. {from}. {left}", standing(goal.kind, value));
    ui.interact(area, ui.scope_id().with(goal.kind.label()), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    ui.add_space(14.0);
}

/// Like [`show`], with the RR a rank holds, if it holds any.
fn standing(kind: Kind, value: f64) -> String {
    match kind {
        Kind::Rank if value % 100.0 != 0.0 => format!("{}, {:.0} RR", show(kind, value), value % 100.0),
        _ => show(kind, value),
    }
}

/// A next step that is close enough to mean something this week.
fn suggestion(kind: Kind, value: f64) -> f64 {
    match kind {
        Kind::Rank => ((value / 100.0).floor() + 1.0) * 100.0,
        Kind::WinRate => (value + 5.0).round().min(100.0),
        Kind::Kd => ((value + 0.1) * 20.0).round() / 20.0,
        Kind::CombatScore => ((value + 15.0) / 5.0).round() * 5.0,
        Kind::Headshots => (value + 3.0).round().min(100.0),
    }
}

pub(super) fn add(
    ui: &mut Ui,
    goals: &[Goal],
    draft: &mut Draft,
    current: &RankRef,
    matches: &[Match],
    now: i64,
    actions: &mut Vec<Action>,
) {
    // From Immortal up the ladder has no fixed steps to aim for.
    let top = rank::TIER_POINTS * 7.0;
    let offered = |kind: Kind| {
        !goals.iter().any(|g| g.kind == kind)
            && kind.measure(current, matches).is_some_and(|v| kind != Kind::Rank || v < top)
    };
    let open: Vec<_> = Kind::ALL.into_iter().filter(|kind| offered(*kind)).collect();
    let Some(&first) = open.first() else { return };
    if !open.contains(&draft.kind) {
        *draft = Draft { kind: first, target: None };
    }
    section(ui, if goals.is_empty() { "Set your first goal" } else { "Set another goal" });
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 38.0;
        let before = draft.kind;
        ComboBox::from_id_salt("goal-kind").width(150.0).selected_text(draft.kind.label()).show_ui(ui, |ui| {
            for kind in open {
                ui.selectable_value(&mut draft.kind, kind, kind.label());
            }
        });
        if draft.kind != before {
            draft.target = None;
        }
        let kind = draft.kind;
        let Some(value) = kind.measure(current, matches) else { return };
        let suggested = suggestion(kind, value);
        let mut target = draft.target.unwrap_or(suggested);
        if kind == Kind::Rank {
            ComboBox::from_id_salt("goal-rank").width(150.0).selected_text(show(kind, target)).show_ui(ui, |ui| {
                let mut step = suggested;
                while step <= top {
                    ui.selectable_value(&mut target, step, show(kind, step));
                    step += 100.0;
                }
            });
        } else {
            let (speed, decimals, limit, unit) = match kind {
                Kind::Kd => (0.01, 2, 5.0, ""),
                Kind::CombatScore => (1.0, 0, 600.0, ""),
                _ => (0.25, 0, 100.0, "%"),
            };
            ui.add(DragValue::new(&mut target).speed(speed).fixed_decimals(decimals).range(0.0..=limit).suffix(unit))
                .on_hover_text("Drag to change, or click to type");
        }
        if target != suggested {
            draft.target = Some(target);
        }
        if ui.add_enabled_ui(target > value, |ui| primary(ui, "Set goal")).inner.clicked() {
            actions.push(Action::SetGoal(Goal { kind, target, start: value, set_at: now }));
        }
        muted(ui, format!("You're at {}", standing(kind, value)));
    });
}

fn streaks(ui: &mut Ui, matches: &[Match], now: i64) {
    section(ui, "Streaks");
    let results = result_streak(matches);
    let today = format::day_number(now);
    let days: Vec<_> = matches.iter().map(|m| format::day_number(m.played_at)).collect();
    let (running, longest) = day_streak(&days, today);
    let count = |n: u32, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let current = results.current.map_or_else(
        || "None".into(),
        |(result, n)| match result {
            MatchResult::Victory => count(n, "win", "wins"),
            MatchResult::Defeat => count(n, "loss", "losses"),
            MatchResult::Other => count(n, "draw", "draws"),
        },
    );
    figures(
        ui,
        &[
            Figure::new("Current streak", current),
            Figure::new("Best win streak", count(results.best_wins, "win", "wins")),
            Figure::new("Playing streak", count(running, "day", "days")),
            Figure::new("Longest playing streak", count(longest, "day", "days")),
        ],
    );
    ui.add_space(12.0);
    let on = |day: i64| {
        let games = matches.iter().filter(move |m| format::day_number(m.played_at) == day);
        games.map(|m| m.result).collect::<Vec<_>>()
    };
    let active = (0..DAYS).filter(|back| !on(today - back).is_empty()).count();
    let words =
        format!("You played on {active} of the last {DAYS} days. Every dot is a match: green for won, red for lost.");
    ui.label(text(words, theme::body(14.0), SOFT));
    calendar(ui, now, today, on);
}

/// The last four weeks, oldest first: a column a day, a dot a match.
fn calendar(ui: &mut Ui, now: i64, today: i64, on: impl Fn(i64) -> Vec<MatchResult>) {
    const DOT: f32 = 7.0;
    let days: Vec<_> = (0..DAYS).rev().map(|back| (back, on(today - back))).collect();
    let tallest = days.iter().map(|d| d.1.len()).max().unwrap_or(0).clamp(3, 8);
    let step = (ui.available_width() / DAYS as f32).min(34.0);
    let rise = 2.0 * DOT + 4.0;
    let height = rise * tallest as f32 + 34.0;
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let ground = area.bottom() - 24.0;
    for (index, (back, games)) in days.into_iter().enumerate() {
        let column = Rect::from_min_max(
            pos2(area.left() + step * index as f32, area.top()),
            pos2(area.left() + step * (index + 1) as f32, ground),
        );
        let response = ui.interact(column, ui.scope_id().with(("day", back)), Sense::hover());
        if response.hovered() {
            ui.painter().rect_filled(column, 6, Color32::from_white_alpha(20));
        }
        // Days without a match keep their place.
        let rest = pos2(column.center().x, ground - 3.0);
        ui.painter().circle_filled(rest, 1.5, MUTED);
        for (level, result) in games.iter().take(tallest).enumerate() {
            let at = pos2(column.center().x, ground - DOT - 2.0 - rise * level as f32);
            ui.painter().circle_filled(at, DOT, result_color(*result));
        }
        let count = |wanted| games.iter().filter(|r| **r == wanted).count();
        let day = format::date(now - back * 86_400_000, now);
        let words = match games.len() {
            0 => format!("{day}: no matches"),
            _ => format!("{day}: {} won, {} lost", count(MatchResult::Victory), count(MatchResult::Defeat)),
        };
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
        response.on_hover_text(words);
    }
    let font = theme::body(13.0);
    let end = area.left() + step * DAYS as f32;
    let (left, right) = (pos2(area.left(), area.bottom()), pos2(end, area.bottom()));
    ui.painter().text(left, Align2::LEFT_BOTTOM, "4 weeks ago", font.clone(), MUTED);
    ui.painter().text(right, Align2::RIGHT_BOTTOM, "Today", font, MUTED);
}
