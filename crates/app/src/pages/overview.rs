use aventas_core::model::{Breakdown, Dashboard, MatchResult, Player};
use aventas_core::recap::Recap;
use eframe::egui::{
    Align, CursorIcon, Frame, Layout, Margin, Rect, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use super::progress::climb;
use crate::foil::{self, Finish, Hold};
use crate::share::Subject;
use crate::state::{Action, Data, Page, View};
use crate::theme::{self, LOSS, PANEL, SOFT, TEXT, WIN};
use crate::widgets::{
    Hero, Scene, display, form_strip, hero, match_tiles, message, meter, muted, panel_part, primary, quiet, remote,
    secondary, section, text, tiles_across, title,
};
use crate::{art, format};

pub fn overview(ui: &mut Ui, data: &Data, view: &View, now: i64, actions: &mut Vec<Action>) {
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
                format!(
                    "{} region, level {}. Updated {}.",
                    player.region,
                    player.account_level,
                    format::ago(player.last_updated, now)
                )
            };
            ui.label(text(status, theme::body(14.0), SOFT));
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
            changes: true,
        };
        let mut wanted = None;
        hero(ui, &opening, &mut refresh, Some(|ui: &mut Ui, area: Rect| wanted = invite(ui, area, data, player)));
        if let Some(page) = wanted {
            actions.push(Action::Go(page));
        }
        body(ui, data, view, dashboard, now, actions);
    });
}

/// The way into the player's story and card, with the card itself at the far
/// side where there is room for it.
fn invite(ui: &mut Ui, area: Rect, data: &Data, player: &Player) -> Option<Page> {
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
    if area.width() > 1000.0 && data.card.front.is_some() {
        let place = Rect::from_center_size(pos2(area.right() - 104.0, area.top() - 40.0), vec2(176.0, 220.0));
        let response = ui.interact(place, ui.scope_id().with("card"), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Your card"));
        let near = ui.ctx().animate_bool_responsive(response.id, response.hovered() || response.has_focus());
        let held = foil::held(ui, place);
        let hold = Hold { turn: held.turn - 0.28 * (1.0 - near), roll: 0.12 * (1.0 - near), ..held };
        foil::draw(ui, place.scale_from_center(1.0 + 0.06 * near), &data.card, Finish::of(&player.current_rank), hold);
        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            wanted = Some(Page::Card);
        }
    }
    wanted
}

fn body(ui: &mut Ui, data: &Data, view: &View, dashboard: &Dashboard, now: i64, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.label(text("Last matches", theme::semibold(18.0), TEXT).extra_letter_spacing(-0.4));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if quiet(ui, "All matches").clicked() {
                actions.push(Action::Go(Page::Matches));
            }
        });
    });
    // One full row, however many fit across the window.
    let across = tiles_across(ui.available_width()).clamp(1, 6);
    let games: Vec<_> = dashboard.recent_matches.iter().take(across).collect();
    if let Some(game) = ui.scope(|ui| match_tiles(ui, &games, now)).inner {
        actions.push(Action::Go(Page::Match(game.id.clone())));
    }
    ui.add_space(28.0);

    let gap = 32.0;
    let side = 320.0;
    let main = ui.available_width() - gap - side;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(vec2(main, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(main);
            ui.spacing_mut().item_spacing.x = 8.0;
            let history = data.progress.data.as_ref().map(|p| p.rank_history.as_slice()).unwrap_or_default();
            if history.len() > 1 {
                climb(ui, history, view.whole_climb, 300.0, now, actions);
                if quiet(ui, "See progress").clicked() {
                    actions.push(Action::Go(Page::Progress));
                }
            }
            if !dashboard.insights.is_empty() {
                section(ui, "What stands out");
                insights(ui, &dashboard.insights);
                if quiet(ui, "All insights").clicked() {
                    actions.push(Action::Go(Page::Insights));
                }
            }
        });
        ui.add_space(gap);
        ui.allocate_ui_with_layout(vec2(side, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(side);
            Frame::new().fill(PANEL).corner_radius(theme::CARD).inner_margin(Margin::same(18)).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                glance(ui, data, dashboard, now, actions);
            });
        });
    });
}

fn glance(ui: &mut Ui, data: &Data, dashboard: &Dashboard, now: i64, actions: &mut Vec<Action>) {
    let form: Vec<_> = dashboard.recent_matches.iter().take(10).map(|m| m.result).collect();
    let count = |wanted| form.iter().filter(|r| **r == wanted).count();
    let tally = format!("{} won, {} lost", count(MatchResult::Victory), count(MatchResult::Defeat));
    panel_part(ui, true, &format!("Last {}, newest first", form.len()), &tally, |ui| form_strip(ui, &form));

    last_week(ui, data, now, actions);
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

/// The week before this one, for as long as this one lasts.
fn last_week(ui: &mut Ui, data: &Data, now: i64, actions: &mut Vec<Action>) {
    let (start, end) = (format::week_start(now, 1), format::week_start(now, 0));
    let Some(list) = &data.matches.data else { return };
    let Some(week) = Recap::week(&list.items, start, end) else { return };
    let tally = format!("{} won, {} lost", week.count(MatchResult::Victory), week.count(MatchResult::Defeat));
    panel_part(ui, false, "Last week", &tally, |ui| {
        if let Some(rr) = week.rr {
            let change = format::signed(f64::from(rr), 0, " RR").unwrap_or_else(|| "0 RR".into());
            ui.label(display(change, 28.0).color(if rr < 0 { LOSS } else { WIN }));
        }
        if let Some(best) = &week.best {
            muted(ui, format!("Best agent {}, {} of {} won", best.name, best.won, best.games));
        }
        if quiet(ui, "Share last week").clicked() {
            actions.push(Action::Share(Subject::Recap(Box::new(week.clone()))));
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
            meter(ui, ui.available_width() - 48.0, row.win_rate, TEXT);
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
