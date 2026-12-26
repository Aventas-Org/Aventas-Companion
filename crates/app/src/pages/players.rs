use aventas_core::model::Breakdown;
use aventas_core::rank;
use eframe::egui::{Align, Key, Layout, TextEdit, Ui, vec2};

use crate::format;
use crate::state::{Action, Data, Page, View};
use crate::table::{self, Cell, left, right};
use crate::theme::{self, MUTED, TEXT};
use crate::widgets::{
    form_strip, header, message, muted, primary, quiet, rank_block, remote, section, statistics_strip, text,
};

/// The API's own limits for a search term.
const TERM: std::ops::RangeInclusive<usize> = 2..=32;

pub fn players(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    header(ui, "Players", |_| {});
    ui.horizontal(|ui| {
        let field = ui.add(
            TextEdit::singleline(&mut view.search)
                .hint_text("Riot ID, such as Nova#AVNT")
                .char_limit(*TERM.end())
                .desired_width(320.0)
                .margin(vec2(10.0, 8.0)),
        );
        let ready = TERM.contains(&view.search.split('#').next().unwrap_or_default().trim().chars().count());
        let submit = ui.add_enabled_ui(ready, |ui| primary(ui, "Search")).inner.clicked();
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if ready && (submit || entered) {
            actions.push(Action::Search);
        }
    });
    ui.add_space(8.0);
    if data.search.untouched() {
        muted(ui, "Finds Aventas members who made their profile public.");
        return;
    }
    remote(ui, &data.search, actions, |ui, found, actions| {
        if found.players.is_empty() {
            message(
                ui,
                "No public profile found",
                "Check the spelling. Members only appear here if they made their profile public.",
                |_| {},
            );
            return;
        }
        let columns =
            [left("Player", 1.8), left("Region", 0.7), right("Level", 0.7), left("Rank", 1.2), left("Peak", 1.2)];
        let rows: Vec<_> = found
            .players
            .iter()
            .map(|p| {
                vec![
                    Cell::Name(format!("{}#{}", p.riot_id, p.tagline)),
                    Cell::Text(p.region.clone()),
                    Cell::Number(p.account_level.to_string()),
                    Cell::Text(rank::label(&p.current_rank)),
                    Cell::Muted(rank::label(&p.peak_rank)),
                ]
            })
            .collect();
        if let Some(index) = table::show(ui, "players", &columns, None, &rows, true) {
            actions.push(Action::Go(Page::Player(found.players[index].handle.clone())));
        }
    });
}

pub fn player(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    if quiet(ui, "Back to search").clicked() {
        actions.push(Action::Go(Page::Players));
    }
    ui.add_space(8.0);
    remote(ui, &data.player, actions, |ui, found, _| {
        let profile = &found.player;
        let who = &profile.summary;
        ui.horizontal(|ui| {
            ui.label(text(&who.riot_id, theme::semibold(26.0), TEXT));
            ui.label(text(format!("#{}", who.tagline), theme::body(20.0), MUTED));
        });
        muted(ui, format!("{} region, level {}", who.region, who.account_level));
        ui.add_space(12.0);
        let Some(statistics) = &profile.statistics else {
            message(
                ui,
                "No matches yet",
                "This player's profile is public, but no matches have been recorded.",
                |_| {},
            );
            return;
        };
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(216.0, 130.0), Layout::top_down(Align::Min), |ui| {
                rank_block(ui, &who.current_rank, &who.peak_rank);
            });
            ui.add_space(16.0);
            ui.vertical(|ui| {
                muted(ui, "Latest results, newest first");
                form_strip(ui, &profile.recent_form);
            });
        });
        ui.add_space(12.0);
        statistics_strip(ui, statistics, false);
        muted(ui, format!("Across {} competitive matches.", statistics.games));
        ui.spacing_mut().item_spacing.x = 32.0;
        ui.columns(2, |columns| {
            section(&mut columns[0], "Top agents");
            top(&mut columns[0], "top-agents", "Agent", &profile.top_agents);
            section(&mut columns[1], "Top maps");
            top(&mut columns[1], "top-maps", "Map", &profile.top_maps);
        });
    });
}

fn top(ui: &mut Ui, id: &str, name: &'static str, rows: &[Breakdown]) {
    let cells: Vec<_> = rows
        .iter()
        .map(|row| {
            vec![
                Cell::Name(row.name.clone()),
                Cell::Number(row.games.to_string()),
                Cell::Number(format::percent(row.win_rate)),
                Cell::Number(format::ratio(row.kd)),
            ]
        })
        .collect();
    let columns = [left(name, 1.4), right("Played", 0.9), right("Win rate", 1.0), right("K/D", 0.8)];
    table::show(ui, id, &columns, None, &cells, false);
}
