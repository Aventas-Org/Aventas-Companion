//! The inside of one match: the scoreboard, its rounds and the member's part.

use aventas_core::art::Slot;
use aventas_core::model::Match;
use aventas_core::rounds::{HalfStats, Hits, Kill, Lobby, LobbyPlayer, Mine, Round, Side};
use eframe::egui::{
    Align, Align2, CornerRadius, CursorIcon, Layout, Rect, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::replay;
use crate::art;
use crate::format;
use crate::state::Action;
use crate::table::{self, Cell, Column, left, right};
use crate::theme::{self, EDGE, HOVER, LOSS, MUTED, PANEL, SOFT, TEXT, WIN};
use crate::widgets::{Figure, display, figures, focus_ring, meter, muted, section, text};

const PLAYERS: [Column; 9] = [
    left("Player", 2.6),
    right("Combat score", 1.1),
    right("K", 0.6),
    right("D", 0.6),
    right("A", 0.6),
    right("K/D", 0.8),
    right("Damage/round", 1.1),
    right("Headshots", 1.0),
    right("First kills", 0.9),
];

/// Rounds in a half. After both, sides swap every round.
const HALF: usize = 12;

fn team(side: Side) -> &'static str {
    if side == Side::Ally { "Your team" } else { "Other team" }
}

pub fn scoreboard(ui: &mut Ui, lobby: &Lobby, game: &Match) {
    for (side, won) in [(Side::Ally, game.rounds_won), (Side::Enemy, game.rounds_lost)] {
        section(ui, &format!("{}, {won} rounds", team(side)));
        let mut players: Vec<_> = lobby.players.iter().enumerate().filter(|(_, p)| p.side == side).collect();
        players.sort_by(|a, b| b.1.acs.total_cmp(&a.1.acs));
        let rows: Vec<_> = players.into_iter().map(|(at, player)| player_row(player, lobby.first_kills(at))).collect();
        table::show(ui, team(side), &PLAYERS, None, &rows, false);
    }
    ui.add_space(12.0);
    muted(ui, "Riot lets apps name only players who agreed to share their stats, so everyone else is listed by agent.");
}

fn player_row(player: &LobbyPlayer, first_kills: usize) -> Vec<Cell> {
    let kd = f64::from(player.kills) / f64::from(player.deaths.max(1));
    let name = if player.you { Some("You".into()) } else { player.name.clone() };
    vec![
        Cell::Player { agent: player.agent.clone(), name, you: player.you },
        Cell::Number(format::int(player.acs)),
        Cell::Number(player.kills.to_string()),
        Cell::Number(player.deaths.to_string()),
        Cell::Number(player.assists.to_string()),
        Cell::Tinted(format::ratio(kd), if kd >= 1.0 { WIN } else { LOSS }),
        Cell::Number(format::int(player.adr)),
        Cell::Number(format::percent(player.headshot_percent)),
        Cell::Number(first_kills.to_string()),
    ]
}

/// Every round in order: up for a win, down for a loss.
pub fn timeline(ui: &mut Ui, lobby: &Lobby, picked: Option<usize>, actions: &mut Vec<Action>) {
    let count = lobby.rounds.len();
    let breaks = (count.saturating_sub(1) / HALF).min(2);
    let gap = 18.0;
    let step = ((ui.available_width() - gap * breaks as f32) / count.max(1) as f32).min(56.0);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 92.0), Sense::hover());
    let middle = area.top() + 36.0;
    for (index, round) in lobby.rounds.iter().enumerate() {
        let x = area.left() + step * index as f32 + gap * (index / HALF).min(2) as f32;
        let slot = Rect::from_min_size(pos2(x, area.top()), vec2(step, area.height()));
        let response = ui.interact(slot, ui.scope_id().with(("round", index)), Sense::click());
        let mine = lobby.mine(round);
        let words = format!("Round {}, {}", index + 1, summary(round, &mine));
        let on = picked == Some(index);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &words));
        if on || response.hovered() {
            ui.painter().rect_filled(slot.shrink2(vec2(1.0, 0.0)), 6, if on { HOVER } else { PANEL });
        }
        let color = if round.won { WIN } else { LOSS };
        let (top, bottom) = if round.won { (middle - 30.0, middle - 2.0) } else { (middle + 2.0, middle + 30.0) };
        let bar = Rect::from_min_max(pos2(slot.left() + 4.0, top), pos2(slot.right() - 4.0, bottom));
        ui.painter().rect_filled(bar, CornerRadius::same(4), color);
        if mine.kills > 0 {
            let at = bar.center();
            ui.painter().text(at, Align2::CENTER_CENTER, mine.kills, theme::semibold(14.0), theme::BG);
        }
        let number = pos2(slot.center().x, area.bottom() - 10.0);
        let ink = if on { TEXT } else { MUTED };
        ui.painter().text(number, Align2::CENTER_CENTER, index + 1, theme::number(12.0), ink);
        focus_ring(ui, &response);
        if response.clicked() {
            actions.push(Action::ShowRound(index));
            replay::reveal(ui);
        }
        response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(words);
    }
    muted(ui, "Up is a round won, down is a round lost. The number inside is your kills. Pick a round to see it.");
}

fn summary(round: &Round, mine: &Mine) -> String {
    let result = if round.won { "won" } else { "lost" };
    let kills = if mine.kills == 1 { "1 kill".into() } else { format!("{} kills", mine.kills) };
    format!("{result} by {}, {kills}", round.outcome.words())
}

/// One round, kill by kill.
pub fn round(ui: &mut Ui, lobby: &Lobby, index: usize) {
    let Some(round) = lobby.rounds.get(index) else { return };
    let mine = lobby.mine(round);
    ui.add_space(24.0);
    let color = if round.won { WIN } else { LOSS };
    ui.horizontal(|ui| {
        ui.label(display(format!("Round {}", index + 1), 32.0));
        ui.add_space(6.0);
        ui.label(display(if round.won { "Won" } else { "Lost" }, 32.0).color(color));
    });
    let half = if round.attacking { "Attacking" } else { "Defending" };
    ui.label(text(format!("{half}, decided by {}", round.outcome.words()), theme::body(14.0), SOFT));
    ui.add_space(18.0);
    let mut row = vec![
        Figure::new("Your kills", mine.kills.to_string()),
        Figure::new("Your assists", mine.assists.to_string()),
        Figure::new("You", if mine.died { "Died" } else { "Survived" }.into()),
    ];
    if let Some(spent) = round.spent {
        row.push(Figure::new("Credits spent", format::grouped(spent)));
    }
    if let Some(clutch) = mine.clutch {
        let result = if clutch.won { "won" } else { "lost" };
        row.push(Figure::new("Clutch", format!("1v{} {result}", clutch.enemies)));
    }
    figures(ui, &row);

    section(ui, "Kills in order");
    if round.kills.is_empty() {
        muted(ui, "Nobody died this round.");
    }
    for (order, kill) in round.kills.iter().enumerate() {
        kill_row(ui, lobby, kill, order == 0);
    }
}

pub fn who(player: &LobbyPlayer) -> String {
    let name = if player.you { Some("You") } else { player.name.as_deref() };
    name.map_or_else(|| player.agent.clone(), |name| format!("{name} ({})", player.agent))
}

fn kill_row(ui: &mut Ui, lobby: &Lobby, kill: &Kill, first: bool) {
    let (Some(killer), Some(victim)) = (lobby.players.get(kill.killer), lobby.players.get(kill.victim)) else { return };
    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width().min(760.0), 46.0), Sense::hover());
    let ours = killer.side == Side::Ally;
    if killer.you || victim.you {
        ui.painter().rect_filled(row.shrink2(vec2(0.0, 2.0)), theme::RADIUS, PANEL);
    }
    let y = row.center().y;
    let bar = Rect::from_center_size(pos2(row.left() + 2.0, y), vec2(4.0, 24.0));
    ui.painter().rect_filled(bar, 2, if ours { WIN } else { LOSS });
    let time = format!("{}:{:02}", kill.at / 60_000, kill.at / 1_000 % 60);
    ui.painter().text(pos2(row.left() + 20.0, y), Align2::LEFT_CENTER, &time, theme::number(13.0), MUTED);

    let player = |x: f32, player: &LobbyPlayer| {
        art::agent_icon(ui, Rect::from_center_size(pos2(x + 15.0, y), Vec2::splat(30.0)), &player.agent);
        let font = if player.you { theme::semibold(14.0) } else { theme::medium(14.0) };
        ui.painter().text(pos2(x + 40.0, y), Align2::LEFT_CENTER, who(player), font, TEXT);
    };
    let (from, weapon, to) = (row.left() + 76.0, row.left() + 270.0, row.left() + 420.0);
    player(from, killer);
    ui.painter().text(pos2(weapon, y), Align2::LEFT_CENTER, &kill.weapon, theme::body(14.0), SOFT);
    // An arrow, so the order reads without knowing the colours.
    let line = Stroke::new(1.5, EDGE);
    let (start, end) = (pos2(weapon + 84.0, y), pos2(to - 18.0, y));
    ui.painter().line_segment([start, end], line);
    ui.painter().line_segment([end - vec2(5.0, 4.0), end], line);
    ui.painter().line_segment([end - vec2(5.0, -4.0), end], line);
    player(to, victim);
    if first {
        ui.painter().text(
            row.right_center() - vec2(12.0, 0.0),
            Align2::RIGHT_CENTER,
            "First kill",
            theme::body(13.0),
            SOFT,
        );
    }
    let words = format!("{time}, {} killed {} with {}", who(killer), who(victim), kill.weapon);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
}

/// What the member did across the whole match.
pub fn your_stats(ui: &mut Ui, lobby: &Lobby) {
    let rounds: Vec<Mine> = lobby.rounds.iter().map(|r| lobby.mine(r)).collect();
    let count = |test: fn(&Mine) -> bool| rounds.iter().filter(|m| test(m)).count().to_string();
    let clutches = rounds.iter().filter_map(|m| m.clutch);
    let (won, faced) = (clutches.clone().filter(|c| c.won).count(), clutches.count());
    ui.add_space(8.0);
    figures(
        ui,
        &[
            Figure::new("KAST", format::percent(lobby.kast())),
            Figure::new("First kills", count(|m| m.first_kill)),
            Figure::new("First deaths", count(|m| m.first_death)),
            Figure::new("3 or more kills", count(|m| m.kills >= 3)),
            Figure::new("Clutches won", format!("{won} of {faced}")),
        ],
    );
    ui.add_space(6.0);
    muted(ui, "KAST is the share of rounds where you got a kill or an assist, survived, or were traded.");

    let gap = 48.0;
    let width = ((ui.available_width() - gap) / 2.0).floor();
    let pair = |ui: &mut Ui, first: &dyn Fn(&mut Ui), second: &dyn Fn(&mut Ui)| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, part) in [first, second].into_iter().enumerate() {
                if index > 0 {
                    ui.add_space(gap);
                }
                ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.x = 8.0;
                    part(ui);
                });
            }
        });
    };
    pair(ui, &|ui| half(ui, "Attack", lobby.half(true)), &|ui| half(ui, "Defence", lobby.half(false)));
    pair(ui, &|ui| weapons(ui, lobby), &|ui| {
        if let Some(hits) = lobby.hits {
            landed(ui, hits);
        }
    });
    duels(ui, lobby);
}

fn half(ui: &mut Ui, name: &str, half: HalfStats) {
    section(ui, name);
    figures(
        ui,
        &[
            Figure::new("Rounds won", format!("{} of {}", half.won, half.played)),
            Figure::new("Kills", half.kills.to_string()),
            Figure::new("Deaths", half.deaths.to_string()),
        ],
    );
}

/// A name, a figure and a bar that share one line of words.
fn share(ui: &mut Ui, name: &str, value: &str, percent: f64) {
    ui.horizontal(|ui| {
        ui.label(text(name, theme::body(14.0), SOFT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(text(value, theme::number(14.0), TEXT));
        });
    });
    let width = ui.available_width();
    meter(ui, width, percent, theme::accent(ui.ctx()));
    ui.add_space(10.0);
}

fn weapons(ui: &mut Ui, lobby: &Lobby) {
    section(ui, "Kills by weapon");
    let weapons = lobby.weapons();
    let most = weapons.first().map_or(1, |w| w.1.max(1));
    if weapons.is_empty() {
        muted(ui, "You didn't get a kill in this match.");
    }
    for (weapon, kills) in weapons {
        share(ui, weapon, &kills.to_string(), f64::from(kills) * 100.0 / f64::from(most));
    }
}

fn landed(ui: &mut Ui, hits: Hits) {
    section(ui, "Where your shots landed");
    let all = f64::from((hits.head + hits.body + hits.leg).max(1));
    for (name, count) in [("Head", hits.head), ("Body", hits.body), ("Legs", hits.leg)] {
        let percent = f64::from(count) * 100.0 / all;
        share(ui, name, &format!("{} ({count} hits)", format::percent(percent)), percent);
    }
}

/// How often the member used each ability. Riot counts them for the match, but
/// doesn't say when or where.
pub fn utility(ui: &mut Ui, lobby: &Lobby) {
    let you = &lobby.players[lobby.me()];
    let Some(casts) = you.casts else { return };
    section(ui, "Utility you used");
    let names = art::abilities(ui, &you.agent);
    let rounds = lobby.rounds.len().max(1) as f64;
    let all = [
        (Slot::Grenade, "Ability on C", casts.grenade),
        (Slot::Ability1, "Ability on Q", casts.ability1),
        (Slot::Ability2, "Ability on E", casts.ability2),
        (Slot::Ultimate, "Ultimate", casts.ultimate),
    ];
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 40.0;
        for (slot, plain, count) in all {
            let name = names.iter().find(|(s, _)| *s == slot).map_or(plain, |(_, name)| name.as_str());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let (icon, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                art::kill_icon(ui, icon, &you.agent, name);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(text(name, theme::body(13.0), MUTED));
                    ui.label(display(count.to_string(), 24.0));
                    ui.label(text(format!("{:.1} a round", f64::from(count) / rounds), theme::body(13.0), SOFT));
                });
            });
        }
    });
    ui.add_space(8.0);
    muted(ui, "Riot counts each ability for the whole match. It doesn't record when or where it was used.");
}

const DUELS: [Column; 4] =
    [left("Against", 2.4), right("You killed them", 1.0), right("They killed you", 1.0), right("Difference", 1.0)];

fn duels(ui: &mut Ui, lobby: &Lobby) {
    section(ui, "Your duels");
    let rows: Vec<_> = lobby
        .duels()
        .into_iter()
        .map(|(player, kills, deaths)| {
            let ahead = f64::from(kills) - f64::from(deaths);
            let difference = match format::signed(ahead, 0, "") {
                None => Cell::Muted("Even".into()),
                Some(words) => Cell::Tinted(words, if ahead > 0.0 { WIN } else { LOSS }),
            };
            vec![
                Cell::Player { agent: player.agent.clone(), name: player.name.clone(), you: false },
                Cell::Number(kills.to_string()),
                Cell::Number(deaths.to_string()),
                difference,
            ]
        })
        .collect();
    table::show(ui, "duels", &DUELS, None, &rows, false);
}
