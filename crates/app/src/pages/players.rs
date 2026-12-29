use aventas_core::model::Breakdown;
use eframe::egui::{CornerRadius, Key, Rect, TextEdit, Ui, pos2, vec2};

use crate::art;
use crate::format;
use crate::state::{Action, Data, Page, View};
use crate::table::{self, Cell, left, right};
use crate::widgets::{
    Hero, Scene, form_strip, header, hero, message, muted, primary, quiet, remote, secondary, section, title,
};

/// The API's own limits for a search term.
const TERM: std::ops::RangeInclusive<usize> = 2..=32;

pub fn players(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    header(ui, "Players", Scene::default());
    if data.search.untouched() {
        // Sova, the scout, keeps the empty page company, behind the controls.
        let seen = ui.clip_rect();
        // In a narrow window Sova steps partly out of it, clear of the button.
        let aside = (920.0 - seen.width()).max(0.0);
        let left = seen.right() + aside - 620.0;
        let figure =
            Rect::from_min_max(pos2(left, seen.top() + 24.0), seen.max + vec2(aside, 0.0)).expand2(vec2(80.0, 0.0));
        art::agent_portrait(ui, figure, "Sova", 1.2, CornerRadius::ZERO);
    }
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
        let sample = data.profile.data.as_ref().is_some_and(|p| p.meta.is_demo);
        muted(
            ui,
            if sample {
                "Search for Ember to see a sample player."
            } else {
                "Finds Aventas members who made their profile public."
            },
        );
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
            [left("Player", 1.8), left("Region", 0.7), right("Level", 0.7), left("Rank", 1.4), left("Peak", 1.4)];
        let rows: Vec<_> = found
            .players
            .iter()
            .map(|p| {
                vec![
                    Cell::Name(format!("{}#{}", p.riot_id, p.tagline)),
                    Cell::Text(p.region.clone()),
                    Cell::Number(p.account_level.to_string()),
                    Cell::Rank(p.current_rank.clone()),
                    Cell::Rank(p.peak_rank.clone()),
                ]
            })
            .collect();
        if let Some(index) = table::show(ui, "players", &columns, None, &rows, true) {
            actions.push(Action::Go(Page::Player(found.players[index].handle.clone())));
        }
    });
}

pub fn player(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    let back = |ui: &mut Ui, actions: &mut Vec<Action>| {
        if quiet(ui, "Back to search").clicked() {
            actions.push(Action::Go(Page::Players));
        }
    };
    // The hero has its own place for the link.
    if data.player.data.as_ref().is_none_or(|p| p.player.statistics.is_none()) {
        back(ui, actions);
        ui.add_space(8.0);
    }
    remote(ui, &data.player, actions, |ui, found, actions| {
        let profile = &found.player;
        let who = &profile.summary;
        let Some(statistics) = &profile.statistics else {
            title(ui, format!("{}#{}", who.riot_id, who.tagline));
            message(
                ui,
                "No matches yet",
                "This player's profile is public, but no matches have been recorded.",
                |_| {},
            );
            return;
        };
        let opening = Hero {
            name: &who.riot_id,
            tag: Some(&who.tagline),
            rank: &who.current_rank,
            peak: &who.peak_rank,
            pro: None,
            scene: Scene {
                map: profile.top_maps.first().map(|m| m.name.as_str()),
                agent: profile.top_agents.first().map(|a| a.name.as_str()),
            },
            lately: None,
            statistics,
            changes: false,
        };
        let controls = |ui: &mut Ui| {
            if secondary(ui, "Compare with me").clicked() {
                actions.push(Action::Go(Page::Compare(who.handle.clone())));
            }
            ui.add_space(8.0);
            form_strip(ui, &profile.recent_form);
            ui.add_space(8.0);
            back(ui, actions);
        };
        hero(ui, &opening, controls, None::<fn(&mut Ui, Rect)>);
        muted(
            ui,
            format!(
                "{} region, level {}. Averages cover {} ranked matches.",
                who.region, who.account_level, statistics.games
            ),
        );
        ui.spacing_mut().item_spacing.x = 32.0;
        ui.columns(2, |columns| {
            section(&mut columns[0], "Top agents");
            top(&mut columns[0], "top-agents", "Agent", Cell::Agent, &profile.top_agents);
            section(&mut columns[1], "Top maps");
            top(&mut columns[1], "top-maps", "Map", Cell::Map, &profile.top_maps);
        });
    });
}

fn top(ui: &mut Ui, id: &str, name: &'static str, picture: fn(String) -> Cell, rows: &[Breakdown]) {
    let cells: Vec<_> = rows
        .iter()
        .map(|row| {
            vec![
                picture(row.name.clone()),
                Cell::Number(row.games.to_string()),
                Cell::Number(format::percent(row.win_rate)),
                Cell::Number(format::ratio(row.kd)),
            ]
        })
        .collect();
    let columns = [left(name, 1.8), right("Played", 0.9), right("Win rate", 1.0), right("K/D", 0.8)];
    table::show(ui, id, &columns, None, &cells, false);
}
