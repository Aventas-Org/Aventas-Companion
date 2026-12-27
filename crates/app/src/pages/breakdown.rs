use std::cmp::Ordering;

use aventas_core::model::Breakdown;
use eframe::egui::Ui;

use super::last_played;
use crate::format;
use crate::state::{Action, Data, Sort, View};
use crate::table::{self, Cell, left, right};
use crate::widgets::{Scene, header, message, muted, period_picker, remote};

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
    table::show(ui, name, &columns, Some(sort), &cells, false);
    if rows.iter().any(|row| row.games < 5) {
        ui.add_space(4.0);
        muted(ui, "Win rates from fewer than 5 matches can swing a lot.");
    }
}

pub fn agents(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    let top = |rows: &aventas_core::model::Agents| rows.agents.iter().max_by_key(|a| a.games).map(|a| a.name.clone());
    let agent = data.agents.data.as_ref().and_then(top);
    header(ui, "Agents", Scene { agent: agent.as_deref(), ..last_played(data, 0) });
    period_picker(ui, view.period, actions);
    ui.add_space(8.0);
    remote(ui, &data.agents, actions, |ui, data, _| {
        breakdown(ui, "Agent", Cell::AgentCard, &data.agents, &mut view.agent_sort)
    });
}

pub fn maps(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    let top = |rows: &aventas_core::model::Maps| rows.maps.iter().max_by_key(|m| m.games).map(|m| m.name.clone());
    let map = data.maps.data.as_ref().and_then(top);
    header(ui, "Maps", Scene { map: map.as_deref(), agent: None });
    period_picker(ui, view.period, actions);
    ui.add_space(8.0);
    remote(ui, &data.maps, actions, |ui, data, _| breakdown(ui, "Map", Cell::MapCard, &data.maps, &mut view.map_sort));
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
