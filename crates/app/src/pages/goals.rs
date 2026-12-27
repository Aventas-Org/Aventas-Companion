use aventas_core::goals::{Goal, Kind, WINDOW, day_streak, result_streak};
use aventas_core::model::{Match, MatchResult, RankRef};
use aventas_core::rank;
use eframe::egui::{
    Align, ComboBox, CornerRadius, DragValue, Frame, Layout, Margin, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, vec2,
};

use super::last_played;
use crate::state::{Action, Data, Draft, View};
use crate::theme::{self, EDGE, HOVER, MUTED, NOTICE, PANEL, TEXT, WIN};
use crate::widgets::{Figure, figures, header, message, meter, muted, primary, quiet, remote, section, text};
use crate::{art, format};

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
    header(ui, "Goals", last_played(data, 3));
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
        Kind::Rank => format!("{left:.0} RR to go"),
        Kind::CombatScore => format!("{} to go", left.ceil()),
    }
}

fn card(ui: &mut Ui, goal: &Goal, value: f64, now: i64, actions: &mut Vec<Action>) {
    let reached = goal.reached(value);
    Frame::new().fill(PANEL).corner_radius(theme::CARD).inner_margin(Margin::symmetric(20, 16)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.horizontal(|ui| {
            if goal.kind == Kind::Rank {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                art::rank_emblem(ui, rect, &rank::at(goal.target));
            }
            let target = show(goal.kind, goal.target);
            let name = match goal.kind {
                Kind::Rank => format!("Reach {target}"),
                kind => format!("{target} {}", kind.label().to_lowercase().replace("k/d", "K/D")),
            };
            ui.label(text(name, theme::semibold(20.0), TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = format!("Remove {} goal", goal.kind.label().to_lowercase().replace("k/d", "K/D"));
                if quiet(ui, "Remove").on_hover_text(label).clicked() {
                    actions.push(Action::RemoveGoal(goal.kind));
                }
                let (words, color) = if reached { ("Reached".into(), WIN) } else { (remaining(goal, value), TEXT) };
                ui.label(text(words, theme::medium(14.0), color));
            });
        });
        meter(ui, ui.available_width(), goal.progress(value) * 100.0, if reached { WIN } else { TEXT });
        let basis = match goal.kind {
            Kind::Rank => String::new(),
            _ => format!(" over your last {WINDOW} competitive matches"),
        };
        muted(
            ui,
            format!(
                "Now {}{basis}. Started at {} on {}.",
                standing(goal.kind, value),
                standing(goal.kind, goal.start),
                format::date(goal.set_at, now)
            ),
        );
    });
}

/// Like [`show`], with the RR a rank holds.
fn standing(kind: Kind, value: f64) -> String {
    match kind {
        Kind::Rank => format!("{}, {:.0} RR", show(kind, value), value % 100.0),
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
    ui.add_space(8.0);
    let played = |day: i64| days.iter().filter(|d| **d == day).count();
    let active = (0..DAYS).filter(|back| played(today - back) > 0).count();
    ui.label(text(
        format!("You played on {active} of the last {DAYS} days. Brighter means more matches."),
        theme::body(14.0),
        TEXT,
    ));
    calendar(ui, now, today, played);
}

/// The last four weeks, oldest first, one square per day.
fn calendar(ui: &mut Ui, now: i64, today: i64, played: impl Fn(i64) -> usize) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let size = ((ui.available_width() + 6.0) / DAYS as f32 - 6.0).min(34.0);
        for back in (0..DAYS).rev() {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            let games = played(today - back);
            let fill = match games {
                0 => PANEL,
                1 => HOVER.lerp_to_gamma(TEXT, 0.45),
                2 => HOVER.lerp_to_gamma(TEXT, 0.7),
                _ => TEXT,
            };
            let corners = CornerRadius::same(5);
            ui.painter().rect_filled(rect, corners, fill);
            if back == 0 {
                ui.painter().rect_stroke(rect, corners, Stroke::new(1.0, EDGE), StrokeKind::Inside);
            }
            let day = format::date(now - back * 86_400_000, now);
            let words = format!("{day}: {games} {}", if games == 1 { "match" } else { "matches" });
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
            response.on_hover_text(words);
        }
    });
    let (labels, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
    let end = labels.left() + (((labels.width() + 6.0) / DAYS as f32 - 6.0).min(34.0) + 6.0) * DAYS as f32 - 6.0;
    let labels = Rect::from_min_max(labels.min, eframe::egui::pos2(end, labels.bottom()));
    let font = theme::body(13.0);
    ui.painter().text(labels.left_center(), eframe::egui::Align2::LEFT_CENTER, "4 weeks ago", font.clone(), MUTED);
    ui.painter().text(labels.right_center(), eframe::egui::Align2::RIGHT_CENTER, "Today", font, MUTED);
}
