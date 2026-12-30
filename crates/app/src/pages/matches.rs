use std::collections::BTreeSet;

use aventas_core::model::{Match, MatchResult};
use eframe::egui::{
    Align2, Color32, ComboBox, CursorIcon, Id, Rect, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::state::{Action, Data, MatchFilter, Page, View};
use crate::theme::{self, LOSS, MUTED, SOFT, TEXT, WIN};
use crate::widgets::{
    Scene, focus_ring, lane, message, muted, paint_fitted, quiet, remote, result_color, rr, secondary, segmented, set,
    text,
};
use crate::{art, format};

const ROW: f32 = 72.0;

fn picker(ui: &mut Ui, id: &str, any: &str, value: &mut Option<String>, options: BTreeSet<&str>) {
    let label = |v: &str| if id == "mode" { format::title_case(v) } else { v.to_owned() };
    let shown = value.as_deref().map_or_else(|| any.to_owned(), label);
    ComboBox::from_id_salt(id).width(126.0).selected_text(text(shown, theme::body(14.0), theme::TEXT)).show_ui(
        ui,
        |ui| {
            ui.selectable_value(value, None, any);
            for option in options {
                ui.selectable_value(value, Some(option.to_owned()), label(option));
            }
        },
    );
}

/// The agents played, to pick one by its face.
fn faces(ui: &mut Ui, picked: &mut Option<String>, items: &[Match]) {
    let mut agents: Vec<(&str, usize)> = Vec::new();
    for game in items {
        match agents.iter_mut().find(|(name, _)| *name == game.agent) {
            Some((_, count)) => *count += 1,
            None => agents.push((&game.agent, 1)),
        }
    }
    agents.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        for (name, _) in agents {
            let on = picked.as_deref() == Some(name);
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::click());
            let words = format!("Only {name}");
            response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &words));
            let lit = on || response.hovered() || picked.is_none();
            art::agent_face(ui, rect.shrink(3.0), name, 18.into(), if lit { 1.0 } else { 0.35 });
            if on {
                ui.painter().circle_stroke(rect.center(), 20.0, Stroke::new(2.0, TEXT));
            }
            focus_ring(ui, &response);
            if response.clicked() {
                *picked = (!on).then(|| name.to_owned());
            }
            response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(words);
        }
    });
}

fn filters(ui: &mut Ui, filter: &mut MatchFilter, items: &[Match]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 38.0;
        let options = [(None, "All"), (Some(MatchResult::Victory), "Wins"), (Some(MatchResult::Defeat), "Losses")];
        if let Some(result) = segmented(ui, filter.result, &options) {
            filter.result = result;
        }
        ui.add_space(4.0);
        picker(ui, "mode", "Any mode", &mut filter.mode, items.iter().map(|m| m.mode.as_str()).collect());
        picker(ui, "map", "Any map", &mut filter.map, items.iter().map(|m| m.map.as_str()).collect());
        if *filter != MatchFilter::default() && quiet(ui, "Clear filters").clicked() {
            *filter = MatchFilter::default();
        }
    });
    ui.add_space(4.0);
    faces(ui, &mut filter.agent, items);
}

/// The match last pointed at, which the window is lit by.
fn pointed() -> Id {
    Id::unique("pointed-match")
}

pub fn matches(ui: &mut Ui, data: &Data, view: &mut View, now: i64, actions: &mut Vec<Action>) {
    if let Some(list) = &data.matches.data {
        let id = ui.data(|d| d.get_temp::<String>(pointed()));
        let shown = || list.items.iter().filter(|m| view.filter.accepts(m));
        let star = shown().find(|m| Some(&m.id) == id.as_ref()).or_else(|| shown().next());
        if let Some(game) = star {
            set(ui, Scene { map: Some(&game.map), agent: Some(&game.agent) });
        }
    }
    let loading = data.matches.loading;
    lane(ui, |ui| {
        remote(ui, &data.matches, actions, |ui, list, actions| {
            if list.items.is_empty() {
                message(ui, "No matches yet", "Matches you play will be listed here.", |_| {});
                return;
            }
            filters(ui, &mut view.filter, &list.items);
            let shown: Vec<_> = list.items.iter().filter(|m| view.filter.accepts(m)).collect();
            if shown.is_empty() {
                ui.add_space(40.0);
                ui.label(text("No matches fit these filters.", theme::body(16.0), SOFT));
            }
            for week in shown.chunk_by(|a, b| format::week_start(a.played_at, 0) == format::week_start(b.played_at, 0))
            {
                heading(ui, week, now);
                if let Some(id) = rows(ui, week, now) {
                    actions.push(Action::Go(Page::Match(id)));
                }
            }
            if list.items.len() < list.total {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled_ui(!loading, |ui| secondary(ui, "Load older matches")).inner.clicked() {
                        actions.push(Action::LoadOlderMatches);
                    }
                    muted(ui, format!("Showing the latest {} of {}", list.items.len(), list.total));
                });
            }
        });
    });
}

/// A week, how it went, and what it was worth.
fn heading(ui: &mut Ui, week: &[&Match], now: i64) {
    let start = format::week_start(week[0].played_at, 0);
    let name = if start == format::week_start(now, 0) {
        "This week".into()
    } else if start == format::week_start(now, 1) {
        "Last week".into()
    } else {
        format!("Week of {}", format::date(start, now))
    };
    let count = |wanted| week.iter().filter(|m| m.result == wanted).count();
    let tally = format!("{} won, {} lost", count(MatchResult::Victory), count(MatchResult::Defeat));
    ui.add_space(26.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let word = paint_fitted(ui, rect.left_center(), Align2::LEFT_CENTER, &name, 24.0, rect.width() * 0.5, TEXT);
    let at = pos2(word.right() + 14.0, word.bottom() - 4.0);
    ui.painter().text(at, Align2::LEFT_BOTTOM, tally, theme::body(14.0), SOFT);
    let ranked: Vec<i32> = week.iter().filter(|m| m.competitive()).filter_map(|m| m.rr_change).collect();
    if !ranked.is_empty() {
        let sum: i32 = ranked.iter().sum();
        let words = format::signed(f64::from(sum), 0, " RR").unwrap_or_else(|| "0 RR".into());
        let color = if sum < 0 { LOSS } else { WIN };
        let at = pos2(rect.right() - 14.0, rect.center().y);
        paint_fitted(ui, at, Align2::RIGHT_CENTER, &words, 24.0, 160.0, color);
    }
}

/// Matches one under another, the score first. Returns the id of the one picked.
pub(super) fn rows(ui: &mut Ui, games: &[&Match], now: i64) -> Option<String> {
    let mut picked = None;
    ui.spacing_mut().item_spacing.y = 2.0;
    for game in games {
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        let (worth, color) = rr(game);
        let score = format::score(game);
        let kda = format!("{}/{}/{}", game.kills, game.deaths, game.assists);
        response.widget_info(|| {
            let (result, mode) = (format::result(game.result), format::title_case(&game.mode));
            let words = format!("Match {result} on {} as {}, {mode}, {score}, {kda}, {worth}", game.map, game.agent);
            WidgetInfo::labeled(Role::Button, true, words)
        });
        if response.clicked() {
            picked = Some(game.id.clone());
        }
        if !ui.is_rect_visible(rect) {
            continue;
        }
        let hot = response.hovered() || response.has_focus();
        if hot {
            ui.data_mut(|d| d.insert_temp(pointed(), game.id.clone()));
        }
        let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot);
        let light = art::agent_light(ui, &game.agent);
        art::wash(ui, rect, light.gamma_multiply(0.26 * near), Color32::TRANSPARENT);
        ui.painter().hline(rect.x_range(), rect.bottom() + 1.0, Stroke::new(1.0, Color32::from_white_alpha(18)));

        // The score steps towards whoever points at it.
        let ink = if game.result == MatchResult::Other { TEXT } else { result_color(game.result) };
        let at = rect.left_center() + vec2(2.0 + 12.0 * near, 0.0);
        paint_fitted(ui, at, Align2::LEFT_CENTER, &score, 38.0, 150.0, ink);
        let face = Rect::from_center_size(pos2(rect.left() + 186.0, rect.center().y), Vec2::splat(42.0));
        art::agent_icon(ui, face, &game.agent);
        let painter = ui.painter();
        let (upper, lower) = (rect.center().y - 1.0, rect.center().y + 3.0);
        let words = face.right() + 14.0;
        painter.text(pos2(words, upper), Align2::LEFT_BOTTOM, &game.map, theme::semibold(17.0), TEXT);
        let when = format::day(game.played_at, now);
        painter.text(pos2(words, lower), Align2::LEFT_TOP, when, theme::body(13.0), SOFT);
        let right = rect.right() - 14.0;
        if game.competitive() && game.rr_change.is_some() {
            let worth = worth.trim_end_matches(" RR");
            paint_fitted(ui, pos2(right, rect.center().y), Align2::RIGHT_CENTER, worth, 26.0, 80.0, color);
        } else {
            painter.text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, &worth, theme::body(14.0), MUTED);
        }
        let middle = right - 112.0;
        painter.text(pos2(middle, upper), Align2::RIGHT_BOTTOM, kda, theme::number(16.0), TEXT);
        let mut detail = format!("{} score", format::int(game.acs));
        if rect.width() > 660.0 {
            detail = format!("{detail}, {} headshots", format::percent(game.headshot_percent));
        }
        painter.text(pos2(middle, lower), Align2::RIGHT_TOP, detail, theme::body(13.0), SOFT);
        focus_ring(ui, &response);
        response.on_hover_cursor(CursorIcon::PointingHand);
    }
    picked
}
