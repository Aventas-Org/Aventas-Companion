use aventas_core::model::{Dashboard, MatchResult};
use aventas_core::recap::Recap;
use eframe::egui::{Align, Layout, Rect, Ui, UiBuilder, vec2};

use super::breakdown::{Kind, pair, strongest};
use super::riot;
use crate::format;
use crate::share::Subject;
use crate::state::{Action, Data, Page};
use crate::theme::{self, LOSS, SOFT, TEXT, WIN};
use crate::widgets::{
    Hero, Scene, display, hero, match_tiles, message, primary, quiet, remote, secondary, section, set, text,
    tiles_across, title,
};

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
                format!("Updated {}.", format::ago(player.last_updated, now))
            };
            ui.label(text(status, theme::body(14.0), SOFT));
        };

        if dashboard.statistics.games == 0 && dashboard.recent_matches.is_empty() {
            set(ui, Scene::default());
            title(ui, &player.riot_id);
            ui.horizontal(refresh);
            message(ui, "No matches yet", riot::first_step(data), |ui| {
                riot::connect(ui, data, actions);
                if quiet(ui, "View sample data").clicked() {
                    actions.push(Action::ViewSample);
                }
            });
            return;
        }
        let ranked: Vec<_> = dashboard.recent_matches.iter().filter(|m| m.competitive()).take(10).collect();
        let changes: Vec<_> = ranked.iter().filter_map(|m| m.rr_change).collect();
        let opening = Hero {
            name: &player.riot_id,
            tag: (player.tagline != "\u{2014}").then_some(player.tagline.as_str()),
            rank: &player.current_rank,
            peak: &player.peak_rank,
            pro: data.pro_look(),
            scene: Scene {
                map: dashboard.maps.first().map(|m| m.name.as_str()),
                agent: dashboard.agents.first().map(|a| a.name.as_str()),
            },
            lately: (!changes.is_empty()).then(|| (changes.iter().sum(), changes.len())),
            statistics: &dashboard.statistics,
        };
        let mut wanted = None;
        hero(ui, &opening, &mut refresh, Some(|ui: &mut Ui, area: Rect| wanted = invite(ui, area)));
        if let Some(page) = wanted {
            actions.push(Action::Go(page));
        }
        body(ui, dashboard, now, actions);
    });
}

/// The way into the player's story and card.
fn invite(ui: &mut Ui, area: Rect) -> Option<Page> {
    let mut wanted = None;
    let row = Rect::from_min_size(area.min, vec2(440.0, 36.0));
    ui.new_child(UiBuilder::new().max_rect(row)).horizontal(|ui| {
        if primary(ui, "Play your story").clicked() {
            wanted = Some(Page::Story);
        }
        if secondary(ui, "Open your card").clicked() {
            wanted = Some(Page::Card);
        }
    });
    wanted
}

/// The latest matches, then what the player does best. Everything else has a
/// page of its own.
fn body(ui: &mut Ui, dashboard: &Dashboard, now: i64, actions: &mut Vec<Action>) {
    ui.add_space(20.0);
    ui.horizontal(|ui| {
        ui.label(display("Last matches", 28.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if quiet(ui, "All matches").clicked() {
                actions.push(Action::Go(Page::Matches));
            }
        });
    });
    ui.add_space(6.0);
    // One full row, and never so many that none of them stands out.
    let across = tiles_across(ui.available_width()).clamp(1, 6);
    let games: Vec<_> = dashboard.recent_matches.iter().take(across).collect();
    if let Some(game) = ui.scope(|ui| match_tiles(ui, &games, now)).inner {
        actions.push(Action::Go(Page::Match(game.id.clone())));
    }

    let (agent, map) = (strongest(&dashboard.agents), strongest(&dashboard.maps));
    if agent.is_none() && map.is_none() {
        return;
    }
    section(ui, "Where you win most");
    let both = [agent.map(|row| (Kind::Agent, row)), map.map(|row| (Kind::Map, row))];
    let both: Vec<_> = both.into_iter().flatten().collect();
    if let Some((kind, name)) = pair(ui, &both) {
        let (pick, page) = match kind {
            Kind::Agent => (Action::PickAgent(name), Page::Agents),
            Kind::Map => (Action::PickMap(name), Page::Maps),
        };
        actions.push(pick);
        actions.push(Action::Go(page));
    }
}

/// The week before this one, for as long as this one lasts.
pub(super) fn last_week(ui: &mut Ui, data: &Data, now: i64, actions: &mut Vec<Action>) {
    let (start, end) = (format::week_start(now, 1), format::week_start(now, 0));
    let Some(list) = &data.matches.data else { return };
    let Some(week) = Recap::week(&list.items, start, end) else { return };
    section(ui, "Last week");
    if let Some(rr) = week.rr {
        let change = format::signed(f64::from(rr), 0, " RR").unwrap_or_else(|| "0 RR".into());
        ui.label(display(change, 60.0).color(if rr < 0 { LOSS } else { WIN }));
    }
    let tally = format!("{} won, {} lost", week.count(MatchResult::Victory), week.count(MatchResult::Defeat));
    ui.label(text(tally, theme::semibold(16.0), TEXT));
    if let Some(best) = &week.best {
        let words = format!("Best agent {}, {} of {} won", best.name, best.won, best.games);
        ui.label(text(words, theme::body(15.0), SOFT));
    }
    ui.add_space(8.0);
    if secondary(ui, "Share last week").clicked() {
        actions.push(Action::Share(Subject::Recap(Box::new(week))));
    }
}

/// Generated observations, each with the numbers behind it.
pub(super) fn insights(ui: &mut Ui, items: &[aventas_core::model::Insight]) {
    for item in items {
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width().min(760.0));
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(text(&item.title, theme::semibold(20.0), TEXT));
            ui.label(text(&item.body, theme::body(15.0), SOFT));
        });
    }
}
