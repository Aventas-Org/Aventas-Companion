use std::cmp::Ordering;

use aventas_core::model::Breakdown;
use eframe::egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Layout, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2, WidgetInfo, lerp, pos2, vec2,
};

use super::fights::fights;
use crate::stage;
use crate::state::{Action, Data, Sort, View};
use crate::table::{self, Cell, left, right};
use crate::theme::{self, BG, SOFT, TEXT};
use crate::widgets::{
    PAGE_TOP, Scene, agent_poster, arrive, focus_ring, message, muted, paint_display, paint_fitted, period_picker,
    poster_foot, remote, section, set,
};
use crate::{art, format};

/// How far down the page the stage reaches, and where the line-up stands.
const STAGE: f32 = 676.0;
const LINE_UP: f32 = 216.0;
const TILE: Vec2 = vec2(146.0, 206.0);

/// Whether a page is about agents or maps.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Agent,
    Map,
}

/// One of `rows` on a stage of its own, with the rest lined up below. Returns
/// the name picked from the line-up.
fn on_stage(
    ui: &mut Ui,
    kind: Kind,
    rows: &[Breakdown],
    picked: Option<&str>,
    controls: impl FnOnce(&mut Ui),
) -> Option<String> {
    let mut rows: Vec<_> = rows.iter().collect();
    rows.sort_by(|a, b| b.games.cmp(&a.games).then(a.name.cmp(&b.name)));
    let found = rows.iter().find(|r| Some(r.name.as_str()) == picked).or(rows.first());
    let window = ui.clip_rect();
    let top = ui.cursor().top() - PAGE_TOP;
    let area = Rect::from_min_size(pos2(window.left(), top), vec2(window.width(), STAGE));
    // With nobody to show there is only the heading.
    let height = if found.is_some() { STAGE - PAGE_TOP } else { 56.0 };
    let (page, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    if let Some(star) = found {
        scenery(ui, kind, area, page, star);
    }
    let row = Rect::from_min_size(page.min, vec2(page.width(), 40.0));
    let bar = &mut ui.new_child(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)));
    controls(bar);
    let star = found?;

    let figures = [
        (star.games.to_string(), "Ranked matches"),
        (format!("{}\u{2013}{}", star.wins, star.losses), "Won and lost"),
        (format::percent(star.win_rate), "Win rate"),
        (format::ratio(star.kd), "K/D"),
        (format::int(star.acs), "Combat score"),
    ];
    let base = page.bottom() - LINE_UP - 78.0;
    for (index, (value, label)) in figures.into_iter().enumerate() {
        let x = page.left() + 130.0 * index as f32;
        let value = paint_display(ui, pos2(x, base), Align2::LEFT_TOP, &value, 32.0, TEXT);
        ui.painter().text(value.left_bottom() + vec2(0.0, 3.0), Align2::LEFT_TOP, label, theme::body(14.0), SOFT);
    }
    let spoken =
        format!("{} on stage: {} ranked matches, {} won", star.name, star.games, format::percent(star.win_rate));
    let words = Rect::from_min_max(pos2(page.left(), row.bottom() + 8.0), pos2(page.center().x, base + 50.0));
    ui.interact(words, ui.scope_id().with("star"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));

    let line = Rect::from_min_max(pos2(page.left(), page.bottom() - LINE_UP), page.max);
    let line = &mut ui.new_child(UiBuilder::new().max_rect(line));
    ScrollArea::horizontal()
        .id_salt("line-up")
        .show(line, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                rows.iter().filter(|row| tile(ui, kind, row, row.name == star.name)).last().map(|row| row.name.clone())
            })
            .inner
        })
        .inner
}

fn scenery(ui: &mut Ui, kind: Kind, area: Rect, page: Rect, star: &Breakdown) {
    let sway = stage::sway(ui);
    // Whoever comes on is lit from nothing.
    let shown = arrive(ui, ("star", &star.name), 0.5);
    let word = star.name.to_uppercase();
    let at = pos2(page.left() - 4.0, area.top() + 246.0) + sway * -8.0 - vec2((1.0 - shown) * 40.0, 0.0);
    let wash = area.with_max_x(lerp(area.x_range(), 0.62));
    let mut wall = ui.new_child(UiBuilder::new().max_rect(area));
    wall.set_clip_rect(area.intersect(ui.clip_rect()));
    match kind {
        Kind::Agent => {
            let light = art::agent_light(ui, &star.name);
            stage::set_light(ui, light);
            let middle = lerp(area.x_range(), 0.79);
            stage::glow(
                &wall,
                pos2(middle, area.top() + 250.0) + sway * -10.0,
                vec2(area.width() * 0.52, 470.0),
                light,
                0.55 * shown,
            );
            stage::motes(&wall, area.with_min_x(area.center().x), light);
            paint_fitted(ui, at, Align2::LEFT_CENTER, &word, 250.0, page.width() * 0.68, light.gamma_multiply(shown));
            let figure = middle + sway.x * 10.0 + (1.0 - shown) * 40.0;
            art::agent_figure(&wall, area, &star.name, figure, area.top() + 74.0, 960.0, shown);
        }
        Kind::Map => {
            art::map_splash(&wall, area.expand(14.0).translate(sway * -8.0), &star.name, CornerRadius::ZERO);
            ui.painter().rect_filled(area, 0, BG.gamma_multiply(0.2 + 0.5 * (1.0 - shown)));
            art::wash(ui, wash, BG.gamma_multiply(0.85), Color32::TRANSPARENT);
            paint_fitted(ui, at, Align2::LEFT_CENTER, &word, 250.0, page.width() * 0.8, TEXT.gamma_multiply(shown));
        }
    }
    art::wash_down(ui, area.with_min_y(area.top() + 270.0), Color32::TRANSPARENT, BG);
}

fn tile(ui: &mut Ui, kind: Kind, row: &Breakdown, on: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(TILE, Sense::click());
    let spoken = format!("Show {}", row.name);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &spoken));
    if ui.is_rect_visible(rect) {
        let hot = response.hovered() || response.has_focus();
        let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot || on);
        if kind == Kind::Agent {
            agent_poster(ui, rect, &row.name, near);
        } else {
            art::map_splash(ui, rect, &row.name, theme::CARD);
            ui.painter().rect_filled(rect, theme::CARD, BG.gamma_multiply(0.45 * (1.0 - near)));
            poster_foot(ui, rect);
        }
        let corner = rect.left_bottom() + vec2(14.0, -13.0);
        let words = format!("{} ranked", row.games);
        let words = ui.painter().text(corner, Align2::LEFT_BOTTOM, words, theme::body(13.0), SOFT);
        ui.painter().text(
            words.left_top() - vec2(0.0, 1.0),
            Align2::LEFT_BOTTOM,
            &row.name,
            theme::semibold(16.0),
            TEXT,
        );
        if on {
            ui.painter().rect_stroke(rect, theme::CARD, Stroke::new(2.0, TEXT), StrokeKind::Inside);
        }
    }
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// The most played, each on a poster of its own. Returns the one picked, where
/// they lead somewhere.
pub(super) fn posters(ui: &mut Ui, kind: Kind, rows: &[Breakdown], leads: bool) -> Option<String> {
    const GAP: f32 = 12.0;
    let rows = &rows[..rows.len().min(3)];
    let height = if kind == Kind::Agent { 268.0 } else { 172.0 };
    let width = ui.available_width();
    let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    // Two or fewer still take a third each, so the row keeps its rhythm.
    let across = (width + GAP) / 3.0 - GAP;
    let mut picked = None;
    for (index, row) in rows.iter().enumerate() {
        let rect = Rect::from_min_size(area.min + vec2((across + GAP) * index as f32, 0.0), vec2(across, height));
        let sense = if leads { Sense::click() } else { Sense::hover() };
        let response = ui.interact(rect, ui.scope_id().with(("poster", &row.name)), sense);
        let games = if row.games == 1 { "1 match".into() } else { format!("{} matches", row.games) };
        let words = format!("{games}, {} K/D", format::ratio(row.kd));
        let won = format::percent(row.win_rate);
        response.widget_info(|| {
            let kind = if leads { Role::Button } else { Role::Label };
            WidgetInfo::labeled(kind, true, format!("{}: {won} won, {words}", row.name))
        });
        let hot = response.hovered() || response.has_focus();
        let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot);
        match kind {
            Kind::Agent => wide_agent(ui, rect, &row.name, near),
            Kind::Map => {
                art::map_splash(ui, rect, &row.name, theme::CARD);
                ui.painter().rect_filled(rect, theme::CARD, BG.gamma_multiply(0.34 - 0.2 * near));
                poster_foot(ui, rect);
            }
        }
        let foot = pos2(rect.left() + 20.0, rect.bottom() - 18.0);
        let line = ui.painter().text(foot, Align2::LEFT_BOTTOM, words, theme::body(14.0), SOFT);
        let room = if kind == Kind::Agent { across * 0.54 } else { across - 130.0 };
        let name = line.left_top() - vec2(0.0, 2.0);
        paint_fitted(ui, name, Align2::LEFT_BOTTOM, &row.name, 34.0, room, TEXT);
        let (at, align, size) = match kind {
            Kind::Agent => (rect.min + vec2(18.0, 16.0), Align2::LEFT_TOP, 66.0),
            Kind::Map => (rect.right_bottom() - vec2(18.0, 14.0), Align2::RIGHT_BOTTOM, 44.0),
        };
        let share = paint_fitted(ui, at, align, &won, size, across * 0.5, TEXT);
        if kind == Kind::Agent {
            let under = share.left_bottom() + vec2(2.0, -4.0);
            ui.painter().text(under, Align2::LEFT_TOP, "won", theme::body(14.0), SOFT);
        }
        focus_ring(ui, &response);
        if leads && response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            picked = Some(row.name.clone());
        }
    }
    picked
}

/// An agent at the right of a wide poster, in their own light.
fn wide_agent(ui: &mut Ui, rect: Rect, name: &str, near: f32) {
    let light = art::agent_light(ui, name);
    ui.painter().rect_filled(rect, theme::CARD, BG.lerp_to_gamma(light, 0.2 + 0.18 * near));
    let middle = rect.left() + rect.width() * 0.72;
    let mut lit = ui.new_child(UiBuilder::new().max_rect(rect));
    lit.set_clip_rect(rect.shrink(4.0).intersect(ui.clip_rect()));
    stage::glow(&lit, pos2(middle, rect.top() + 110.0), vec2(190.0, 170.0), light, 0.6);
    let frame = rect.shrink2(vec2(1.0, 0.0)).with_max_y(rect.bottom() - 14.0);
    art::agent_figure(ui, frame, name, middle, rect.top() + 14.0 - 8.0 * near, 470.0 + 26.0 * near, 1.0);
    poster_foot(ui, rect);
}

fn order(a: &Breakdown, b: &Breakdown, sort: Sort) -> Ordering {
    let by = match sort.column {
        0 => a.name.cmp(&b.name),
        1 => a.games.cmp(&b.games),
        2 => a.wins.cmp(&b.wins),
        3 => a.win_rate.total_cmp(&b.win_rate),
        4 => a.kd.total_cmp(&b.kd),
        5 => a.acs.total_cmp(&b.acs),
        6 => a.adr.total_cmp(&b.adr),
        _ => a.headshot_percent.total_cmp(&b.headshot_percent),
    };
    // Ties fall back to most played, then name, whichever way the sort runs.
    (if sort.descending { by.reverse() } else { by }).then(b.games.cmp(&a.games)).then(a.name.cmp(&b.name))
}

fn breakdown(ui: &mut Ui, name: &'static str, picture: fn(String) -> Cell, rows: &[Breakdown], sort: &mut Sort) {
    if rows.is_empty() {
        set(ui, Scene::default());
        message(ui, "No matches yet", "Play a competitive match to start building this table.", |_| {});
        return;
    }
    let columns = [
        left(name, 2.6),
        right("Played", 0.8),
        right("Won and lost", 1.1),
        right("Win rate", 0.9),
        right("K/D", 0.8),
        right("Combat score", 1.1),
        right("Damage per round", 1.4),
        right("Headshots", 1.25),
    ];
    let mut rows: Vec<_> = rows.iter().collect();
    rows.sort_by(|a, b| order(a, b, *sort));
    let cells: Vec<_> = rows
        .iter()
        .map(|row| {
            vec![
                picture(row.name.clone()),
                Cell::Number(row.games.to_string()),
                Cell::Number(format!("{}\u{2013}{}", row.wins, row.losses)),
                Cell::Number(format::percent(row.win_rate)),
                Cell::Number(format::ratio(row.kd)),
                Cell::Number(format::int(row.acs)),
                Cell::Number(format::int(row.adr)),
                Cell::Number(format::percent(row.headshot_percent)),
            ]
        })
        .collect();
    table::show(ui, name, &columns, Some(sort), &cells);
    if rows.iter().any(|row| row.games < 5) {
        ui.add_space(4.0);
        muted(ui, "Win rates from fewer than 5 matches can swing a lot.");
    }
}

pub fn agents(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    let rows = data.agents.data.as_ref().map(|a| a.agents.as_slice()).unwrap_or_default();
    let picker = |ui: &mut Ui| period_picker(ui, view.period, actions);
    if let Some(name) = on_stage(ui, Kind::Agent, rows, view.agent.as_deref(), picker) {
        actions.push(Action::PickAgent(name));
    }
    remote(ui, &data.agents, actions, |ui, data, _| {
        if !data.agents.is_empty() {
            section(ui, "Side by side");
        }
        breakdown(ui, "Agent", Cell::AgentCard, &data.agents, &mut view.agent_sort)
    });
}

pub fn maps(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    let rows = data.maps.data.as_ref().map(|m| m.maps.as_slice()).unwrap_or_default();
    let picker = |ui: &mut Ui| period_picker(ui, view.period, actions);
    if let Some(name) = on_stage(ui, Kind::Map, rows, view.map.as_deref(), picker) {
        actions.push(Action::PickMap(name));
    }
    let combat = data.combat.data.as_ref();
    remote(ui, &data.maps, actions, |ui, data, actions| {
        if !data.maps.is_empty() {
            let picked = data.maps.iter().find(|m| Some(&m.name) == view.map.as_ref());
            let most = data.maps.iter().max_by(|a, b| a.games.cmp(&b.games).then(b.name.cmp(&a.name)));
            if let (Some(star), Some(combat)) = (picked.or(most), combat) {
                section(ui, &format!("Your fights on {}", star.name));
                fights(ui, combat, &star.name, view.fights, actions);
            }
            section(ui, "Side by side");
        }
        breakdown(ui, "Map", Cell::MapCard, &data.maps, &mut view.map_sort)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use aventas_core::{api::Api, demo::Demo, model::Period};

    #[test]
    fn sorts_both_ways_with_stable_ties() {
        let mut rows = Api::new(Demo::default()).agents(Period::All).unwrap().agents;
        rows.sort_by(|a, b| order(a, b, Sort { column: 3, descending: true }));
        assert!(rows.windows(2).all(|w| w[0].win_rate >= w[1].win_rate));
        let tied: Vec<_> = rows.iter().filter(|r| r.win_rate == 0.0).map(|r| r.games).collect();
        assert!(tied.windows(2).all(|w| w[0] >= w[1]));
        rows.sort_by(|a, b| order(a, b, Sort { column: 0, descending: false }));
        assert!(rows.windows(2).all(|w| w[0].name < w[1].name));
    }
}
