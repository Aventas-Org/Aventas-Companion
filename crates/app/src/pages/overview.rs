use aventas_core::model::{Breakdown, Dashboard};
use eframe::egui::{Align, Layout, Ui, vec2};

use super::match_row;
use crate::state::{Action, Data, Page};
use crate::table::{self, Cell, Column, left, right};
use crate::theme::{self, MUTED, TEXT};
use crate::widgets::{RANK_CARD, message, muted, quiet, rank_card, remote, secondary, section, statistics_strip, text};
use crate::{charts, format};

const RECENT: [Column; 6] = [
    left("Result", 0.9),
    right("Score", 0.75),
    left("Map", 0.95),
    left("Agent", 1.35),
    right("K/D/A", 1.0),
    right("Played", 1.55),
];

pub fn overview(ui: &mut Ui, data: &Data, now: i64, actions: &mut Vec<Action>) {
    let refreshing = data.dashboard.loading;
    remote(ui, &data.dashboard, actions, |ui, dashboard, actions| {
        let player = &dashboard.player;
        ui.horizontal(|ui| {
            ui.label(text(&player.riot_id, theme::semibold(26.0), TEXT));
            if player.tagline != "\u{2014}" {
                ui.label(text(format!("#{}", player.tagline), theme::body(20.0), MUTED));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled_ui(!refreshing, |ui| secondary(ui, "Refresh")).inner.clicked() {
                    actions.push(Action::Refresh);
                }
                let status = if refreshing {
                    "Refreshing\u{2026}".into()
                } else {
                    format!("Updated {}", format::ago(player.last_updated, now))
                };
                ui.label(text(status, theme::body(13.0), MUTED));
            });
        });
        ui.add_space(12.0);

        if dashboard.statistics.games == 0 && dashboard.recent_matches.is_empty() {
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
        body(ui, dashboard, now, actions);
    });
}

fn body(ui: &mut Ui, dashboard: &Dashboard, now: i64, actions: &mut Vec<Action>) {
    ui.horizontal_top(|ui| {
        let card = (ui.available_width() * 0.4).max(380.0);
        ui.allocate_ui_with_layout(vec2(card, RANK_CARD), Layout::top_down(Align::Min), |ui| {
            let main = dashboard.agents.first().map(|a| a.name.as_str());
            rank_card(ui, &dashboard.player.current_rank, &dashboard.player.peak_rank, main);
        });
        ui.add_space(20.0);
        ui.vertical(|ui| {
            if let Some(id) = charts::form(ui, &dashboard.recent_matches, 146.0, now) {
                actions.push(Action::Go(Page::Match(id)));
            }
        });
    });
    ui.add_space(12.0);
    statistics_strip(ui, &dashboard.statistics, true);
    ui.label(text(
        format!(
            "Across {} competitive matches. Changes compare your last 10 with the 10 before.",
            dashboard.statistics.games
        ),
        theme::body(13.0),
        MUTED,
    ));

    let gap = 32.0;
    let width = ui.available_width();
    if width < 860.0 {
        recent(ui, dashboard, now, actions);
        ui.spacing_mut().item_spacing.x = gap;
        ui.columns(2, |columns| {
            section(&mut columns[0], "Most played agents");
            summary(&mut columns[0], "agents", "Agent", &dashboard.agents, Page::Agents, actions);
            section(&mut columns[1], "Most played maps");
            summary(&mut columns[1], "maps", "Map", &dashboard.maps, Page::Maps, actions);
        });
    } else {
        let side = (width - gap) * 0.38;
        let main = width - gap - side;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(vec2(main, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(main);
                recent(ui, dashboard, now, actions);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(vec2(side, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(side);
                section(ui, "Most played agents");
                summary(ui, "agents", "Agent", &dashboard.agents, Page::Agents, actions);
                section(ui, "Most played maps");
                summary(ui, "maps", "Map", &dashboard.maps, Page::Maps, actions);
            });
        });
    }

    if !dashboard.insights.is_empty() {
        section(ui, "What stands out");
        insights(ui, &dashboard.insights);
    }
}

fn recent(ui: &mut Ui, dashboard: &Dashboard, now: i64, actions: &mut Vec<Action>) {
    section(ui, "Recent matches");
    let games = &dashboard.recent_matches[..dashboard.recent_matches.len().min(9)];
    let rows: Vec<_> = games
        .iter()
        .map(|game| {
            let mut row = match_row(game, now);
            // Drop the columns the full Matches page adds.
            row.drain(5..8);
            row[2] = Cell::Text(game.map.clone());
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

fn summary(ui: &mut Ui, id: &str, name: &'static str, rows: &[Breakdown], page: Page, actions: &mut Vec<Action>) {
    let columns = [left(name, 1.8), right("Played", 0.9), right("Win rate", 1.0), right("K/D", 0.8)];
    let cells: Vec<_> = rows
        .iter()
        .map(|row| {
            vec![
                if page == Page::Agents { Cell::Agent(row.name.clone()) } else { Cell::Map(row.name.clone()) },
                Cell::Number(row.games.to_string()),
                Cell::Number(format::percent(row.win_rate)),
                Cell::Number(format::ratio(row.kd)),
            ]
        })
        .collect();
    if table::show(ui, id, &columns, None, &cells, true).is_some() {
        actions.push(Action::Go(page));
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
