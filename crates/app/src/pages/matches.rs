use std::collections::BTreeSet;

use aventas_core::model::{Match, MatchResult};
use eframe::egui::{ComboBox, Ui};

use super::{MATCH_COLUMNS, last_played, match_row};
use crate::format;
use crate::state::{Action, Data, MatchFilter, Page, View};
use crate::table::{self, Cell, Column, left, right};
use crate::theme;
use crate::widgets::{Scene, header, message, muted, quiet, remote, secondary, segmented, text};

/// What fits while a match is open beside the list.
const BESIDE: [Column; 5] =
    [left("Match", 2.6), right("Score", 0.9), right("K/D/A", 1.1), right("RR", 0.7), right("Played", 1.3)];

fn picker(ui: &mut Ui, id: &str, any: &str, value: &mut Option<String>, options: BTreeSet<&str>) {
    let label = |v: &str| if id == "mode" { format::title_case(v) } else { v.to_owned() };
    let shown = value.as_deref().map_or_else(|| any.to_owned(), label);
    ComboBox::from_id_salt(id).width(132.0).selected_text(text(shown, theme::body(14.0), theme::TEXT)).show_ui(
        ui,
        |ui| {
            ui.selectable_value(value, None, any);
            for option in options {
                ui.selectable_value(value, Some(option.to_owned()), label(option));
            }
        },
    );
}

fn filters(ui: &mut Ui, filter: &mut MatchFilter, items: &[Match]) {
    ui.horizontal_wrapped(|ui| {
        let options = [(None, "All"), (Some(MatchResult::Victory), "Wins"), (Some(MatchResult::Defeat), "Losses")];
        if let Some(result) = segmented(ui, filter.result, &options) {
            filter.result = result;
        }
        ui.add_space(8.0);
        picker(ui, "mode", "Any mode", &mut filter.mode, items.iter().map(|m| m.mode.as_str()).collect());
        picker(ui, "agent", "Any agent", &mut filter.agent, items.iter().map(|m| m.agent.as_str()).collect());
        picker(ui, "map", "Any map", &mut filter.map, items.iter().map(|m| m.map.as_str()).collect());
        if *filter != MatchFilter::default() && quiet(ui, "Clear filters").clicked() {
            *filter = MatchFilter::default();
        }
    });
}

pub fn matches(ui: &mut Ui, data: &Data, view: &mut View, now: i64, actions: &mut Vec<Action>) {
    let open = match &view.page {
        Page::Match(id) => Some(id.clone()),
        _ => None,
    };
    // An open match brings its own picture.
    let scene = if open.is_some() { Scene::default() } else { last_played(data, 0) };
    header(ui, "Matches", scene);
    let loading = data.matches.loading;
    remote(ui, &data.matches, actions, |ui, list, actions| {
        if list.items.is_empty() {
            message(ui, "No matches yet", "Matches you play will be listed here.", |_| {});
            return;
        }
        filters(ui, &mut view.filter, &list.items);
        ui.add_space(8.0);
        let shown: Vec<_> = list.items.iter().filter(|m| view.filter.accepts(m)).collect();
        let wins = shown.iter().filter(|m| m.result == MatchResult::Victory).count();
        let losses = shown.iter().filter(|m| m.result == MatchResult::Defeat).count();
        let count = if shown.len() == 1 { "1 match".into() } else { format!("{} matches", shown.len()) };
        muted(ui, format!("{count}, {wins} won and {losses} lost"));
        if shown.is_empty() {
            table::empty_row(ui, "No matches fit these filters.");
        } else {
            let mut rows: Vec<_> = shown.iter().map(|m| match_row(m, now)).collect();
            for (row, game) in rows.iter_mut().zip(&shown) {
                if let Cell::Game { open: marked, .. } = &mut row[0] {
                    *marked = open.as_ref() == Some(&game.id);
                }
                // The open match has the rest beside the list.
                if open.is_some() {
                    row.drain(3..6);
                    row[4] = Cell::Muted(format::title_case(&format::recent(game.played_at, now)));
                }
            }
            let columns = if open.is_some() { &BESIDE[..] } else { &MATCH_COLUMNS[..] };
            if let Some(index) = table::show(ui, "matches", columns, None, &rows, true) {
                actions.push(Action::Go(Page::Match(shown[index].id.clone())));
            }
        }
        if list.items.len() < list.total {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add_enabled_ui(!loading, |ui| secondary(ui, "Load older matches")).inner.clicked() {
                    actions.push(Action::LoadOlderMatches);
                }
                muted(ui, format!("Showing the latest {} of {}", list.items.len(), list.total));
            });
        }
    });
}
