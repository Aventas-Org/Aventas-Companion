use aventas_core::model::{Breakdown, Dashboard, MatchResult};
use aventas_core::rank;
use eframe::egui::{Align, Frame, Layout, Margin, Rect, Sense, Ui, Vec2, vec2};

use super::match_row;
use crate::state::{Action, Data, Page};
use crate::table::{self, Column, left, right};
use crate::theme::{self, MUTED, PANEL, TEXT, WIN};
use crate::widgets::{
    Hero, form_strip, hero, message, meter, muted, panel_part, quiet, remote, secondary, section, statistics_strip,
    text, title,
};
use crate::{art, charts, format};

const RECENT: [Column; 6] = [
    left("Match", 3.0),
    right("Score", 0.95),
    right("K/D/A", 1.2),
    right("K/D", 0.8),
    right("RR", 0.75),
    right("Played", 2.15),
];

pub fn overview(ui: &mut Ui, data: &Data, now: i64, actions: &mut Vec<Action>) {
    let refreshing = data.dashboard.loading;
    remote(ui, &data.dashboard, actions, |ui, dashboard, actions| {
        let player = &dashboard.player;
        let mut refresh = |ui: &mut Ui| {
            if ui.add_enabled_ui(!refreshing, |ui| secondary(ui, "Refresh")).inner.clicked() {
                actions.push(Action::Refresh);
            }
            let status = if refreshing {
                "Refreshing\u{2026}".into()
            } else {
                format!("Updated {}", format::ago(player.last_updated, now))
            };
            ui.label(text(status, theme::body(13.0), TEXT));
        };

        if dashboard.statistics.games == 0 && dashboard.recent_matches.is_empty() {
            ui.horizontal(|ui| {
                title(ui, &player.riot_id);
                ui.with_layout(Layout::right_to_left(Align::Center), refresh);
            });
            message(
                ui,
                "No matches yet",
                "Your account is ready. Matches will appear here once VALORANT account linking opens on Aventas.",
                |ui| {
                    if quiet(ui, "View sample data").clicked() {
                        actions.push(Action::ViewSample);
                    }
                },
            );
            return;
        }
        let opening = Hero {
            name: &player.riot_id,
            tag: (player.tagline != "\u{2014}").then_some(player.tagline.as_str()),
            detail: format!("{} region, level {}", player.region, player.account_level),
            rank: &player.current_rank,
            peak: &player.peak_rank,
            map: dashboard.maps.first().map(|m| m.name.as_str()),
            agent: dashboard.agents.first().map(|a| a.name.as_str()),
        };
        hero(ui, &opening, &mut refresh);
        body(ui, data, dashboard, now, actions);
    });
}

fn body(ui: &mut Ui, data: &Data, dashboard: &Dashboard, now: i64, actions: &mut Vec<Action>) {
    statistics_strip(ui, &dashboard.statistics, true);
    ui.label(text(
        format!(
            "Across {} competitive matches. Changes compare your last 10 with the 10 before.",
            dashboard.statistics.games
        ),
        theme::body(13.0),
        MUTED,
    ));
    let gap = 24.0;
    let side = 320.0;
    let main = ui.available_width() - gap - side;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(vec2(main, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(main);
            recent(ui, dashboard, now, actions);
            if !dashboard.insights.is_empty() {
                section(ui, "What stands out");
                insights(ui, &dashboard.insights);
            }
        });
        ui.add_space(gap);
        ui.allocate_ui_with_layout(vec2(side, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(side);
            section(ui, "At a glance");
            ui.add_space(6.0);
            Frame::new().fill(PANEL).corner_radius(8).inner_margin(Margin::same(18)).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                glance(ui, data, dashboard, actions);
            });
        });
    });
}

fn recent(ui: &mut Ui, dashboard: &Dashboard, now: i64, actions: &mut Vec<Action>) {
    section(ui, "Recent matches");
    let games = &dashboard.recent_matches[..dashboard.recent_matches.len().min(9)];
    let rows: Vec<_> = games
        .iter()
        .map(|game| {
            let mut row = match_row(game, now);
            // Drop the columns the full Matches page adds.
            row.drain(4..6);
            row
        })
        .collect();
    if let Some(index) = table::show(ui, "recent", &RECENT, None, &rows, true) {
        actions.push(Action::Go(Page::Match(games[index].id.clone())));
    }
    ui.add_space(4.0);
    if quiet(ui, "All matches").clicked() {
        actions.push(Action::Go(Page::Matches));
    }
}

fn glance(ui: &mut Ui, data: &Data, dashboard: &Dashboard, actions: &mut Vec<Action>) {
    let form: Vec<_> = dashboard.recent_matches.iter().take(10).map(|m| m.result).collect();
    let count = |wanted| form.iter().filter(|r| **r == wanted).count();
    let tally = format!("{} won, {} lost", count(MatchResult::Victory), count(MatchResult::Defeat));
    panel_part(ui, true, &format!("Last {}, newest first", form.len()), &tally, |ui| form_strip(ui, &form));

    let statistics = &dashboard.statistics;
    let wins = (statistics.win_rate / 100.0 * f64::from(statistics.games)).round();
    panel_part(ui, false, "Win rate", &format!("{wins:.0} of {} won", statistics.games), |ui| {
        ui.label(text(format::percent(statistics.win_rate), theme::number(28.0), TEXT));
        meter(ui, ui.available_width(), statistics.win_rate, WIN);
    });

    let history = data.progress.data.as_ref().map(|p| p.rank_history.as_slice()).unwrap_or_default();
    if let [first, .., last] = history {
        let climb = format!("{} to {}", rank::label(&first.rank), rank::label(&last.rank));
        panel_part(ui, false, &format!("Since {}", format::month(first.at)), &climb, |ui| {
            charts::rank_spark(ui, history, 64.0);
            if quiet(ui, "See progress").clicked() {
                actions.push(Action::Go(Page::Progress));
            }
        });
    }

    panel_part(ui, false, "Most played agents", "Win rate", |ui| {
        top(ui, &dashboard.agents, art::agent_icon, Vec2::splat(28.0));
        if quiet(ui, "All agents").clicked() {
            actions.push(Action::Go(Page::Agents));
        }
    });
    let strip = |ui: &Ui, rect: Rect, name: &str| _ = art::map_strip(ui, rect, name, 4.into());
    panel_part(ui, false, "Most played maps", "Win rate", |ui| {
        top(ui, &dashboard.maps, strip, vec2(48.0, 28.0));
        if quiet(ui, "All maps").clicked() {
            actions.push(Action::Go(Page::Maps));
        }
    });
}

/// Win-rate bars, each beside its picture.
pub(super) fn top(ui: &mut Ui, rows: &[Breakdown], picture: impl Fn(&Ui, Rect, &str), size: Vec2) {
    for row in rows {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            picture(ui, rect, &row.name);
            let name_width = 128.0 - size.x;
            ui.allocate_ui_with_layout(vec2(name_width, 28.0), Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(name_width);
                ui.label(text(&row.name, theme::medium(14.0), TEXT));
            });
            meter(ui, ui.available_width() - 48.0, row.win_rate, WIN);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(text(format::percent(row.win_rate), theme::number(14.0), TEXT));
            });
        });
    }
}

/// Generated observations, each with the numbers behind it.
pub(super) fn insights(ui: &mut Ui, items: &[aventas_core::model::Insight]) {
    for item in items {
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width().min(720.0));
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(text(&item.title, theme::medium(14.0), TEXT));
            muted(ui, &item.body);
        });
    }
}
