use aventas_core::model::{Match, MatchDetail, Statistics};
use aventas_core::rank;
use aventas_core::replay::mapped;
use aventas_core::rounds::Lobby;
use eframe::egui::{Align, Align2, CornerRadius, Layout, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::matches::rows;
use super::review::match_review;
use super::{lobby, replay};
use crate::art;
use crate::format;
use crate::share::Subject;
use crate::state::{Action, Data, MatchTab, Page, Replay, View};
use crate::theme::{self, BG, LINE, LOSS, MUTED, SOFT, TEXT, WIN};
use crate::widgets::{
    Figure, Scene, arrive, backdrop, display, figures, muted, paint_fitted, primary, quiet, remote, result_color, rr,
    secondary, section, segmented, text,
};

/// How far down the picture behind the result reaches.
const SCENE: f32 = 640.0;

/// Everything known about one match, on a page of its own.
pub fn match_detail(ui: &mut Ui, data: &Data, view: &View, now: i64, actions: &mut Vec<Action>) {
    let Page::Match(id) = &view.page else { return };
    let listed = data.matches.data.as_ref().map(|list| list.items.as_slice()).unwrap_or_default();
    // The list already knows enough to open with while the rest loads.
    let known = data.detail.data.as_ref().map(|detail| &detail.game).or_else(|| listed.iter().find(|m| m.id == *id));
    if let Some(game) = known {
        backdrop(ui, Scene { map: Some(&game.map), agent: Some(&game.agent) }, SCENE);
    }
    ui.horizontal(|ui| {
        if secondary(ui, "Back to matches").on_hover_text("Or press Esc").clicked() {
            actions.push(Action::Go(Page::Matches));
        }
        ui.add_space(8.0);
        // Newest first, so the match before in the list was played after.
        if let Some(at) = listed.iter().position(|m| m.id == *id) {
            let newer = at.checked_sub(1).and_then(|i| listed.get(i));
            for (label, other) in [("Newer match", newer), ("Older match", listed.get(at + 1))] {
                if let Some(other) = other
                    && quiet(ui, label).clicked()
                {
                    actions.push(Action::Go(Page::Match(other.id.clone())));
                }
            }
        }
    });
    ui.add_space(20.0);
    remote(ui, &data.detail, actions, |ui, detail, actions| {
        let mut game = detail.game.clone();
        game.rr_change = detail.rr_change.or(game.rr_change);
        let lobby = detail.lobby.as_ref().filter(|lobby| lobby.sound());
        opening(ui, &game, lobby, view, actions);
        ui.add_space(20.0);
        figures(
            ui,
            &[
                Figure::new("Kills", game.kills.to_string()),
                Figure::new("Deaths", game.deaths.to_string()),
                Figure::new("Assists", game.assists.to_string()),
                Figure::new("K/D", format::ratio(game.kd())),
                Figure::new("Combat score", format::int(game.acs)),
                Figure::new("Damage/round", format::int(game.adr)),
                Figure::new("Headshots", format::percent(game.headshot_percent)),
            ],
        );
        ui.add_space(24.0);
        let Some(lobby) = lobby else {
            rounds(ui, &game);
            overview(ui, data, &game, detail, actions);
            same_map(ui, listed, &game, now, actions);
            section(ui, "Rounds and scoreboard");
            muted(ui, "Round-by-round results and the full lobby need Riot match data, which isn't connected yet.");
            return;
        };
        if let Some(tab) = segmented(ui, view.match_tab, &TABS) {
            actions.push(Action::ShowMatchTab(tab));
        }
        ui.add_space(12.0);
        match view.match_tab {
            MatchTab::Overview => {
                lobby::timeline(ui, lobby, None, actions);
                overview(ui, data, &game, detail, actions);
                same_map(ui, listed, &game, now, actions);
            }
            MatchTab::Scoreboard => lobby::scoreboard(ui, lobby, &game),
            MatchTab::Rounds => {
                // The round may come from a longer match.
                let round = view.round.min(lobby.rounds.len() - 1);
                lobby::timeline(ui, lobby, Some(round), actions);
                if mapped(&lobby.rounds[round]) {
                    replay::replay(ui, lobby, &game, round, (view.replay, &view.filming), actions);
                } else {
                    lobby::round(ui, lobby, round);
                }
            }
            MatchTab::YourStats => {
                lobby::your_stats(ui, lobby);
                lobby::utility(ui, lobby);
            }
        }
    });
}

const TABS: [(MatchTab, &str); 4] = [
    (MatchTab::Overview, "Overview"),
    (MatchTab::Scoreboard, "Scoreboard"),
    (MatchTab::Rounds, "Rounds"),
    (MatchTab::YourStats, "Your stats"),
];

/// The review beside how the match compares with the member's own average.
fn overview(ui: &mut Ui, data: &Data, game: &Match, detail: &MatchDetail, actions: &mut Vec<Action>) {
    let gap = 48.0;
    let main = ((ui.available_width() - gap) * 0.56).floor();
    let side = ui.available_width() - gap - main;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let column = Layout::top_down(Align::Min);
        ui.allocate_ui_with_layout(vec2(main, 0.0), column, |ui| {
            ui.set_width(main);
            ui.spacing_mut().item_spacing.x = 8.0;
            match_review(ui, data, game, actions);
        });
        ui.add_space(gap);
        ui.allocate_ui_with_layout(vec2(side, 0.0), column, |ui| {
            ui.set_width(side);
            ui.spacing_mut().item_spacing.x = 8.0;
            let averages = data.dashboard.data.as_ref().map(|d| &d.statistics).filter(|s| s.games > 0);
            if let Some(averages) = averages {
                comparison(ui, game, averages);
            }
            if game.competitive() {
                rank_change(ui, game, detail);
            }
        });
    });
}

/// How it ended, over the map it was played on.
fn opening(ui: &mut Ui, game: &Match, lobby: Option<&Lobby>, view: &View, actions: &mut Vec<Action>) {
    let color = result_color(game.result);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), 168.0), Sense::hover());
        let at = pos2(area.left() - 4.0, area.center().y);
        let score = format::score(game);
        let number = paint_fitted(ui, at, Align2::LEFT_CENTER, &score, 196.0, area.width() * 0.56, color);
        let beside = number.right_center() + vec2(20.0, 0.0);
        let result = format::result(game.result);
        let mut spoken = format!("{result}, {score}");
        if game.competitive() && game.rr_change.is_some() {
            let (change, color) = rr(game);
            paint_fitted(ui, beside + vec2(0.0, 4.0), Align2::LEFT_BOTTOM, result, 34.0, 180.0, TEXT);
            paint_fitted(ui, beside + vec2(0.0, 4.0), Align2::LEFT_TOP, &change, 34.0, 180.0, color);
            spoken = format!("{spoken}, {change}");
        } else {
            paint_fitted(ui, beside, Align2::LEFT_CENTER, result, 34.0, 180.0, TEXT);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
        ui.label(display(format!("{} on {}", game.agent, game.map), 28.0));
        let overtime = if game.rounds_won + game.rounds_lost > 24 { ", overtime" } else { "" };
        let mode = format::title_case(&game.mode);
        let when = format!("{mode}{overtime}, {}", format::full_date(game.played_at));
        ui.label(text(when, theme::body(14.0), SOFT));
    });
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let best = lobby.and_then(|lobby| Some((lobby, lobby.best_round()?)));
        if let Some((lobby, index)) = best {
            best_round(ui, lobby, index, view, actions);
        }
        if secondary(ui, "Share this match").clicked() {
            actions.push(Action::Share(Subject::Match(Box::new(game.clone()))));
        }
    });
}

/// How long before the member's first kill the replay starts, in milliseconds.
const LEAD: u32 = 6_000;

/// Straight to the round most worth seeing again, playing where that can be done.
fn best_round(ui: &mut Ui, lobby: &Lobby, index: usize, view: &View, actions: &mut Vec<Action>) {
    let round = &lobby.rounds[index];
    let mine = lobby.mine(round);
    let plays = mapped(round);
    let label = if plays { "Play your best round" } else { "See your best round" };
    let kills = if mine.kills == 1 { "1 kill".into() } else { format!("{} kills", mine.kills) };
    let clutch = mine.clutch.filter(|c| c.won).map(|c| format!(" and a 1v{} clutch", c.enemies)).unwrap_or_default();
    let words = format!("{kills}{clutch} in round {}", index + 1);
    if primary(ui, label).on_hover_text(words).clicked() {
        actions.push(Action::ShowRound(index));
        if plays {
            let me = lobby.me();
            let first = round.kills.iter().find(|k| k.killer == me).map_or(0, |k| k.at);
            let at = Some(first.saturating_sub(LEAD) as f32);
            actions.push(Action::SetReplay(Replay { at, playing: true, follow: None, ..view.replay }));
            replay::reveal(ui);
        }
    }
}

fn rounds(ui: &mut Ui, game: &Match) {
    let total = (game.rounds_won + game.rounds_lost).max(1) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    let split = rect.left() + rect.width() * game.rounds_won as f32 / total;
    let painter = ui.painter();
    painter.rect_filled(Rect::from_min_max(rect.min, pos2(split - 1.0, rect.bottom())), CornerRadius::same(3), WIN);
    painter.rect_filled(Rect::from_min_max(pos2(split + 1.0, rect.top()), rect.max), CornerRadius::same(3), LOSS);
    muted(ui, format!("{} rounds won, {} lost", game.rounds_won, game.rounds_lost));
}

/// The player's latest other matches on this map, out of those loaded.
fn same_map(ui: &mut Ui, listed: &[Match], game: &Match, now: i64, actions: &mut Vec<Action>) {
    let others: Vec<_> = listed.iter().filter(|m| m.map == game.map && m.id != game.id).take(5).collect();
    if others.is_empty() {
        return;
    }
    section(ui, &format!("Your other matches on {}", game.map));
    if let Some(id) = rows(ui, &others, now) {
        actions.push(Action::Go(Page::Match(id)));
    }
}

type Metric = (&'static str, f64, f64, fn(f64) -> String, usize, &'static str);

/// A bar for this match, with a mark where the player's average falls.
fn comparison(ui: &mut Ui, game: &Match, average: &Statistics) {
    section(ui, "Against your average");
    let metrics: [Metric; 4] = [
        ("K/D", game.kd(), average.kd, format::ratio, 2, ""),
        ("Combat score", game.acs, average.acs, format::int, 0, ""),
        ("Damage per round", game.adr, average.adr, format::int, 0, ""),
        ("Headshots", game.headshot_percent, average.headshot_percent, format::percent, 0, " pts"),
    ];
    let grown = arrive(ui, ("comparison", &game.id), 0.45);
    for (name, this, usual, show, decimals, unit) in metrics {
        let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        let painter = ui.painter();
        let change = format::signed(this - usual, decimals, unit);
        let color = match &change {
            None => MUTED,
            Some(_) if this > usual => WIN,
            Some(_) => LOSS,
        };
        let change = change.unwrap_or_else(|| "Same".into());
        painter.text(row.left_top(), Align2::LEFT_TOP, name, theme::body(14.0), SOFT);
        painter.text(row.right_top(), Align2::RIGHT_TOP, &change, theme::number(14.0), color);
        painter.text(row.right_top() - vec2(76.0, 0.0), Align2::RIGHT_TOP, show(this), theme::semibold(14.0), TEXT);

        // Both start at zero, and the average always falls inside the track.
        let track = Rect::from_min_size(row.min + vec2(0.0, 25.0), vec2(row.width(), 6.0));
        let full = this.max(usual * 1.5).max(f64::EPSILON);
        let along = |value: f64| track.left() + track.width() * (value / full) as f32;
        painter.rect_filled(track, 3, LINE);
        painter.rect_filled(track.with_max_x(track.left() + (along(this) - track.left()) * grown), 3, color);
        let mark = Rect::from_center_size(pos2(along(usual), track.center().y), vec2(3.0, 16.0));
        painter.rect_filled(mark.expand(1.5), 2, BG);
        painter.rect_filled(mark, 1, TEXT);
        let words = format!("{name}: {}, your average is {}", show(this), show(usual));
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
        response.on_hover_text(words);
    }
    let note = format!("The white mark is your average over {} ranked matches.", average.games);
    ui.label(text(note, theme::body(13.0), MUTED));
}

fn rank_change(ui: &mut Ui, game: &Match, detail: &MatchDetail) {
    section(ui, "Rank");
    let at = &detail.rank_at_match;
    let (change, color) = rr(game);
    ui.horizontal(|ui| {
        let (emblem, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        art::rank_emblem(ui, emblem, at);
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(4.0);
            ui.label(display(change, 24.0).color(color));
            muted(ui, format!("at {}, {} RR", rank::label(at), at.rr));
        });
    });
}
