use std::cmp::Ordering;

use aventas_core::model::Breakdown;
use eframe::egui::{Align2, Color32, CursorIcon, Rect, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2};

use super::fights::fights;
use crate::stage;
use crate::state::{Action, Data, Sort, View};
use crate::table::{self, Cell, left, right};
use crate::theme::{self, BG, LOSS, SOFT, TEXT, WIN};
use crate::widgets::{
    Figure, Scene, display, figures, focus_ring, lane, message, muted, opening_set, paint_fitted, poster_foot, remote,
    secondary, section, set, text,
};
use crate::{art, format};

/// Fewer matches than this say little about how someone does.
const FEW: u32 = 5;

/// Whether a page is about agents or maps.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Agent,
    Map,
}

/// Who or what the page is about: the one picked, or the most played.
fn star<'a>(rows: &'a [Breakdown], picked: Option<&str>) -> Option<&'a Breakdown> {
    let most = || rows.iter().max_by(|a, b| a.games.cmp(&b.games).then(b.name.cmp(&a.name)));
    rows.iter().find(|row| Some(row.name.as_str()) == picked).or_else(most)
}

/// The one won most, out of those played enough to tell.
pub(super) fn strongest(rows: &[Breakdown]) -> Option<&Breakdown> {
    let known = rows.iter().filter(|row| row.games >= FEW);
    known.max_by(|a, b| a.win_rate.total_cmp(&b.win_rate).then(a.games.cmp(&b.games)))
}

/// How it goes, in a sentence, beside how everything else goes.
fn verdict(kind: Kind, star: &Breakdown, rows: &[Breakdown]) -> String {
    let (with, rest) = match kind {
        Kind::Agent => ("with", "with your other agents"),
        Kind::Map => ("on", "on other maps"),
    };
    if star.games < FEW {
        let matches = if star.games == 1 { "match" } else { "matches" };
        return format!("Only {} ranked {matches} {with} {} so far, too few to say much.", star.games, star.name);
    }
    let won = format!("You win {} of your matches {with} {}", format::percent(star.win_rate), star.name);
    let others = rows.iter().filter(|row| row.name != star.name);
    let (games, wins) = others.fold((0, 0), |(games, wins), row| (games + row.games, wins + row.wins));
    if games < FEW {
        return format!("{won}.");
    }
    format!("{won}, and {} {rest}.", format::percent(f64::from(wins) * 100.0 / f64::from(games)))
}

/// The name, a sentence and three numbers, at the top of a stats page.
pub(super) fn headline(ui: &mut Ui, name: &str, sentence: &str, items: &[Figure]) {
    ui.label(display(name, 76.0));
    ui.label(text(sentence, theme::body(18.0), TEXT));
    ui.add_space(12.0);
    figures(ui, items);
}

/// One line of a list: a picture, a name and how far along its bar it gets.
pub(super) struct Line<'a> {
    pub name: &'a str,
    pub under: String,
    /// From 0 to 100.
    pub share: f64,
    /// What the share is of, in a word.
    pub unit: &'a str,
    pub color: Color32,
    pub on: bool,
}

pub(super) fn line(ui: &mut Ui, line: &Line, picture: impl FnOnce(&Ui, Rect)) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::click());
    let share = format::percent(line.share);
    let spoken = format!("{}: {}, {share} {}", line.name, line.under, line.unit);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, line.on, &spoken));
    if ui.is_rect_visible(rect) {
        let lit = match (line.on, response.hovered() || response.has_focus()) {
            (true, _) => 26,
            (_, true) => 14,
            _ => 0,
        };
        ui.painter().rect_filled(rect, theme::CARD, Color32::from_white_alpha(lit));
        picture(ui, Rect::from_center_size(pos2(rect.left() + 56.0, rect.center().y), vec2(84.0, 44.0)));
        let left = rect.left() + 116.0;
        let painter = ui.painter();
        let y = rect.center().y;
        painter.text(pos2(left, y), Align2::LEFT_BOTTOM, line.name, theme::semibold(17.0), TEXT);
        painter.text(pos2(left, y + 3.0), Align2::LEFT_TOP, &line.under, theme::body(14.0), SOFT);
        let right = rect.right() - 16.0;
        let unit = painter.text(pos2(right, y + 1.0), Align2::RIGHT_CENTER, line.unit, theme::body(14.0), SOFT);
        paint_fitted(ui, pos2(unit.left() - 6.0, y), Align2::RIGHT_CENTER, &share, 26.0, 90.0, TEXT);
        let track = Rect::from_min_max(pos2(rect.left() + rect.width() * 0.46, y - 4.0), pos2(right - 134.0, y + 4.0));
        painter.rect_filled(track, 4, Color32::from_white_alpha(30));
        let filled = track.width() * (line.share as f32 / 100.0).clamp(0.0, 1.0);
        painter.rect_filled(track.with_max_x(track.left() + filled), 4, line.color);
    }
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Everything played, most played first. Returns the one picked.
fn list(ui: &mut Ui, kind: Kind, rows: &[Breakdown], star: &Breakdown) -> Option<String> {
    let mut rows: Vec<_> = rows.iter().collect();
    rows.sort_by(|a, b| b.games.cmp(&a.games).then(a.name.cmp(&b.name)));
    let mut picked = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for row in rows {
            let entry = Line {
                name: &row.name,
                under: if row.games == 1 { "1 match".into() } else { format!("{} matches", row.games) },
                share: row.win_rate,
                unit: "won",
                // Too few matches to call good or bad.
                color: match row.win_rate {
                    _ if row.games < FEW => SOFT,
                    share if share >= 50.0 => WIN,
                    _ => LOSS,
                },
                on: row.name == star.name,
            };
            let clicked = line(ui, &entry, |ui, place| match kind {
                Kind::Agent => {
                    let face = Rect::from_center_size(place.center(), Vec2::splat(place.height()));
                    art::agent_icon(ui, face, &row.name);
                }
                Kind::Map => art::map_splash(ui, place, &row.name, theme::RADIUS),
            });
            if clicked {
                picked = Some(row.name.clone());
            }
        }
    });
    picked
}

/// Between the few numbers that matter most and all of them.
pub(super) fn numbers_switch(ui: &mut Ui, all: bool, actions: &mut Vec<Action>) {
    if secondary(ui, if all { "Show less" } else { "Show all numbers" }).clicked() {
        actions.push(Action::ShowAllNumbers(!all));
    }
}

/// The most played, side by side.
pub(super) fn posters(ui: &mut Ui, kind: Kind, rows: &[Breakdown]) {
    const GAP: f32 = 12.0;
    let height = if kind == Kind::Agent { 236.0 } else { 172.0 };
    let width = ui.available_width();
    let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    // Two or fewer still take a third each, so the row keeps its rhythm.
    let across = (width + GAP) / 3.0 - GAP;
    for (index, row) in rows.iter().take(3).enumerate() {
        let rect = Rect::from_min_size(area.min + vec2((across + GAP) * index as f32, 0.0), vec2(across, height));
        poster(ui, rect, kind, row, false);
    }
}

/// Two posters across the page. Returns the one picked.
pub(super) fn pair(ui: &mut Ui, both: &[(Kind, &Breakdown)]) -> Option<(Kind, String)> {
    const GAP: f32 = 12.0;
    let width = ui.available_width();
    let (area, _) = ui.allocate_exact_size(vec2(width, 212.0), Sense::hover());
    let across = (width - GAP) / 2.0;
    let mut picked = None;
    for (index, (kind, row)) in both.iter().enumerate() {
        let at = area.min + vec2((across + GAP) * index as f32, 0.0);
        if poster(ui, Rect::from_min_size(at, vec2(across, area.height())), *kind, row, true) {
            picked = Some((*kind, row.name.clone()));
        }
    }
    picked
}

/// Whether it was picked, where it leads somewhere.
fn poster(ui: &mut Ui, rect: Rect, kind: Kind, row: &Breakdown, leads: bool) -> bool {
    let sense = if leads { Sense::click() } else { Sense::hover() };
    let response = ui.interact(rect, ui.scope_id().with(("poster", &row.name)), sense);
    let words = if row.games == 1 { "1 match".into() } else { format!("{} matches", row.games) };
    let won = format::percent(row.win_rate);
    response.widget_info(|| {
        let kind = if leads { Role::Button } else { Role::Label };
        WidgetInfo::labeled(kind, true, format!("{}: {won} won, {words}", row.name))
    });
    let near = f32::from(u8::from(leads && (response.hovered() || response.has_focus())));
    match kind {
        Kind::Agent => wide_agent(ui, rect, &row.name, near),
        Kind::Map => {
            art::map_splash(ui, rect, &row.name, theme::CARD);
            ui.painter().rect_filled(rect, theme::CARD, BG.gamma_multiply(0.34 - 0.14 * near));
            poster_foot(ui, rect);
        }
    }
    let foot = pos2(rect.left() + 20.0, rect.bottom() - 18.0);
    let under = ui.painter().text(foot, Align2::LEFT_BOTTOM, words, theme::body(14.0), SOFT);
    let name = under.left_top() - vec2(0.0, 2.0);
    paint_fitted(ui, name, Align2::LEFT_BOTTOM, &row.name, 34.0, rect.width() * 0.5, TEXT);
    let share = paint_fitted(ui, rect.min + vec2(20.0, 16.0), Align2::LEFT_TOP, &won, 60.0, rect.width() * 0.5, TEXT);
    ui.painter().text(share.left_bottom() + vec2(2.0, -4.0), Align2::LEFT_TOP, "won", theme::body(14.0), SOFT);
    focus_ring(ui, &response);
    leads && response.on_hover_cursor(CursorIcon::PointingHand).clicked()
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
    art::agent_figure(ui, frame, name, middle, rect.top() + 14.0, 470.0, 1.0);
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

fn simple(ui: &mut Ui, kind: Kind, rows: &[Breakdown], star: &Breakdown, actions: &mut Vec<Action>) {
    let items = [
        Figure::new("Matches", star.games.to_string()),
        Figure::new("Won", star.wins.to_string()),
        Figure::new("Kills per death", format::ratio(star.kd)),
    ];
    headline(ui, &star.name, &verdict(kind, star, rows), &items);
    ui.add_space(24.0);
    if let Some(name) = list(ui, kind, rows, star) {
        actions.push(match kind {
            Kind::Agent => Action::PickAgent(name),
            Kind::Map => Action::PickMap(name),
        });
    }
    ui.add_space(12.0);
    numbers_switch(ui, false, actions);
}

pub fn agents(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    let rows = data.agents.data.as_ref().map(|a| a.agents.as_slice()).unwrap_or_default();
    let star = star(rows, view.agent.as_deref());
    let all = view.all_numbers && star.is_some();
    if !all {
        set(ui, Scene { map: None, agent: star.map(|s| s.name.as_str()) });
    }
    remote(ui, &data.agents, actions, |ui, data, actions| match star {
        Some(star) if !all => lane(ui, |ui| simple(ui, Kind::Agent, &data.agents, star, actions)),
        _ => {
            breakdown(ui, "Agent", Cell::AgentCard, &data.agents, &mut view.agent_sort);
            if all {
                ui.add_space(12.0);
                numbers_switch(ui, true, actions);
            }
        }
    });
}

pub fn maps(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    let rows = data.maps.data.as_ref().map(|m| m.maps.as_slice()).unwrap_or_default();
    let star = star(rows, view.map.as_deref());
    let all = view.all_numbers && star.is_some();
    if !all {
        let height = ui.clip_rect().height();
        opening_set(ui, Scene { map: star.map(|s| s.name.as_str()), agent: None }, height);
    }
    let combat = data.combat.data.as_ref();
    remote(ui, &data.maps, actions, |ui, data, actions| {
        let Some(star) = star.filter(|_| !all) else {
            breakdown(ui, "Map", Cell::MapCard, &data.maps, &mut view.map_sort);
            if all {
                ui.add_space(12.0);
                numbers_switch(ui, true, actions);
            }
            return;
        };
        lane(ui, |ui| simple(ui, Kind::Map, &data.maps, star, actions));
        if let Some(combat) = combat {
            section(ui, &format!("Your fights on {}", star.name));
            fights(ui, combat, &star.name, view.fights, actions);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use aventas_core::{api::Api, demo::Demo, model::Period};

    #[test]
    fn says_how_it_goes_in_a_sentence() {
        let rows = Api::new(Demo::default()).agents(Period::All).unwrap().agents;
        let jett = star(&rows, None).unwrap();
        assert_eq!(jett.name, "Jett", "the most played, until one is picked");
        let words = verdict(Kind::Agent, jett, &rows);
        assert!(words.starts_with("You win 73% of your matches with Jett, and "), "{words}");
        let alone = verdict(Kind::Agent, jett, std::slice::from_ref(jett));
        assert_eq!(alone, "You win 73% of your matches with Jett.");
        let rare = rows.iter().find(|row| row.games < FEW).unwrap();
        assert!(verdict(Kind::Agent, rare, &rows).starts_with("Only "));
        assert!(strongest(&rows).unwrap().games >= FEW, "one lucky match isn't a strength");
    }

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
