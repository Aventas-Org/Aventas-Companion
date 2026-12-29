//! The inside of one match: the scoreboard, its rounds and the member's part.

use aventas_core::art::Slot;
use aventas_core::model::Match;
use aventas_core::rounds::{HalfStats, Hits, Kill, Lobby, LobbyPlayer, Mine, Outcome, Round, Side, Tally};
use eframe::egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Layout, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, Vec2,
    WidgetInfo, pos2,
    text::{LayoutJob, TextFormat},
    vec2,
};

use super::replay;
use crate::art;
use crate::format;
use crate::state::Action;
use crate::table::{self, Cell, Column, left, right};
use crate::theme::{self, EDGE, LOSS, MUTED, PANEL, SOFT, TEXT, WIN};
use crate::widgets::{Figure, display, figures, focus_ring, meter, muted, section, text};

const PLAYERS: [Column; 10] = [
    left("Player", 3.2),
    right("Combat score", 1.0),
    right("K/D/A", 1.2),
    right("+/\u{2212}", 0.7),
    right("Damage/round", 1.0),
    right("Headshots", 1.1),
    right("KAST", 0.8),
    right("First kills", 0.75),
    right("First deaths", 0.85),
    right("3+ kills", 0.75),
];

/// Rounds in a half. After both, sides swap every round.
const HALF: usize = 12;

fn team(side: Side) -> &'static str {
    if side == Side::Ally { "Your team" } else { "Other team" }
}

pub fn scoreboard(ui: &mut Ui, lobby: &Lobby, game: &Match) {
    let tallies: Vec<Tally> = (0..lobby.players.len()).map(|at| lobby.tally(at)).collect();
    let best = Best::of(lobby, &tallies);
    for (side, won) in [(Side::Ally, game.rounds_won), (Side::Enemy, game.rounds_lost)] {
        section(ui, &format!("{}, {won} rounds", team(side)));
        let mut players: Vec<_> = lobby.players.iter().zip(&tallies).filter(|(p, _)| p.side == side).collect();
        players.sort_by(|a, b| b.0.acs.total_cmp(&a.0.acs));
        let rows: Vec<_> = players
            .into_iter()
            .enumerate()
            .map(|(place, (player, tally))| {
                // Combat score decides both, as it does in the game.
                let mark = match place {
                    0 if player.acs >= best.acs => Some("Match MVP"),
                    0 => Some("Team MVP"),
                    _ => None,
                };
                player_row(player, tally, &best, mark)
            })
            .collect();
        table::show(ui, team(side), &PLAYERS, None, &rows);
    }
    versus(ui, lobby, &tallies);
    ui.add_space(12.0);
    muted(
        ui,
        "Highlighted figures are the best in the match. KAST is the share of rounds with a kill or an assist, \
         survived, or traded. Riot lets apps name only players who agreed to share their stats, so everyone else is \
         listed by agent.",
    );
}

/// The highest of each figure in the match.
struct Best {
    acs: f64,
    adr: f64,
    headshots: f64,
    ahead: i64,
    tally: Tally,
}

fn ahead(player: &LobbyPlayer) -> i64 {
    i64::from(player.kills) - i64::from(player.deaths)
}

impl Best {
    fn of(lobby: &Lobby, tallies: &[Tally]) -> Self {
        let top = |of: fn(&LobbyPlayer) -> f64| lobby.players.iter().map(of).fold(0.0, f64::max);
        let most = |of: Count| tallies.iter().map(of).max().unwrap_or_default();
        Self {
            acs: top(|p| p.acs),
            adr: top(|p| p.adr),
            headshots: top(|p| p.headshot_percent),
            ahead: lobby.players.iter().map(ahead).max().unwrap_or_default(),
            tally: Tally {
                kast: tallies.iter().map(|t| t.kast).fold(0.0, f64::max),
                first_kills: most(|t| t.first_kills),
                big_rounds: most(|t| t.big_rounds),
                ..Tally::default()
            },
        }
    }
}

fn player_row(player: &LobbyPlayer, tally: &Tally, best: &Best, mark: Option<&'static str>) -> Vec<Cell> {
    let name = if player.you { Some("You".into()) } else { player.name.clone() };
    let figure = |value: f64, best: f64, words: String| {
        if value > 0.0 && value >= best { Cell::Best(words) } else { Cell::Number(words) }
    };
    let count = |value: u32, best: u32| figure(value.into(), best.into(), value.to_string());
    let ahead = ahead(player);
    let difference = format::signed(ahead as f64, 0, "");
    vec![
        Cell::Player { agent: player.agent.clone(), name, you: player.you, mark },
        figure(player.acs, best.acs, format::int(player.acs)),
        Cell::Number(format!("{}/{}/{}", player.kills, player.deaths, player.assists)),
        match difference {
            None => Cell::Muted("0".into()),
            Some(words) if ahead > 0 && ahead >= best.ahead => Cell::Best(words),
            Some(words) => Cell::Tinted(words, if ahead > 0 { WIN } else { LOSS }),
        },
        figure(player.adr, best.adr, format::int(player.adr)),
        figure(player.headshot_percent, best.headshots, format::percent(player.headshot_percent)),
        figure(tally.kast, best.tally.kast, format::percent(tally.kast)),
        count(tally.first_kills, best.tally.first_kills),
        Cell::Number(tally.first_deaths.to_string()),
        count(tally.big_rounds, best.tally.big_rounds),
    ]
}

type Count = fn(&Tally) -> u32;

/// Both teams pulling on the same lines, from the middle out.
fn versus(ui: &mut Ui, lobby: &Lobby, tallies: &[Tally]) {
    section(ui, "Team against team");
    let sum = |side, of: Count| -> u32 {
        lobby.players.iter().zip(tallies).filter(|(p, _)| p.side == side).map(|(_, t)| of(t)).sum()
    };
    let rows: [(&str, Count); 4] = [
        ("First kills", |t| t.first_kills),
        ("Rounds with 3+ kills", |t| t.big_rounds),
        ("Clutches won", |t| t.clutches),
        ("Deaths traded", |t| t.traded),
    ];
    let width = ui.available_width().min(860.0);
    for (name, of) in rows {
        let (ours, theirs) = (sum(Side::Ally, of), sum(Side::Enemy, of));
        let (row, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::hover());
        let (middle, words, value) = (row.center(), 92.0, 34.0);
        let painter = ui.painter();
        painter.text(middle, Align2::CENTER_CENTER, name, theme::body(14.0), SOFT);
        let reach = row.width() / 2.0 - words - value;
        let most = ours.max(theirs).max(1) as f32;
        for (count, way, color, align) in
            [(ours, -1.0, WIN, Align2::RIGHT_CENTER), (theirs, 1.0, LOSS, Align2::LEFT_CENTER)]
        {
            let from = middle.x + way * words;
            let line =
                |long: f32| Rect::from_two_pos(pos2(from, middle.y - 4.0), pos2(from + way * long, middle.y + 4.0));
            painter.rect_filled(line(reach), 4, PANEL);
            if count > 0 {
                painter.rect_filled(line(reach * count as f32 / most), 4, color);
            }
            let ahead = count == ours.max(theirs) && ours != theirs;
            let ink = if ahead { TEXT } else { MUTED };
            painter.text(pos2(from + way * (reach + 10.0), middle.y), align, count, theme::semibold(15.0), ink);
        }
        let spoken = format!("{name}: your team {ours}, other team {theirs}");
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    }
}

/// Every round in order: up for a win, down for a loss.
pub fn timeline(ui: &mut Ui, lobby: &Lobby, picked: Option<usize>, actions: &mut Vec<Action>) {
    let count = lobby.rounds.len();
    let breaks = (count.saturating_sub(1) / HALF).min(2);
    let gap = 18.0;
    let step = ((ui.available_width() - gap * breaks as f32) / count.max(1) as f32).min(64.0);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
    let tiles = area.with_max_y(area.top() + 122.0);
    let middle = area.top() + 51.0;
    for (index, round) in lobby.rounds.iter().enumerate() {
        let x = area.left() + step * index as f32 + gap * (index / HALF).min(2) as f32;
        let slot = Rect::from_min_size(pos2(x, area.top()), vec2(step, tiles.height()));
        let response = ui.interact(slot, ui.scope_id().with(("round", index)), Sense::click());
        let mine = lobby.mine(round);
        let words = format!("Round {}, {}", index + 1, summary(round, &mine));
        let on = picked == Some(index);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &words));
        if on || response.hovered() {
            ui.painter().rect_filled(
                slot.shrink2(vec2(1.0, 0.0)),
                6,
                Color32::from_white_alpha(if on { 44 } else { 22 }),
            );
        }
        let color = if round.won { WIN } else { LOSS };
        let (top, bottom) = if round.won { (middle - 45.0, middle - 2.0) } else { (middle + 2.0, middle + 45.0) };
        let bar = Rect::from_min_max(pos2(slot.left() + 2.0, top), pos2(slot.right() - 2.0, bottom));
        ui.painter().rect_filled(bar, CornerRadius::same(4), color);
        if mine.kills > 0 {
            let at = bar.center();
            ui.painter().text(at, Align2::CENTER_CENTER, mine.kills, theme::poster(18.0), theme::BG);
        }
        // How it ended goes in the half the tile leaves empty.
        let empty = pos2(slot.center().x, if round.won { middle + 20.0 } else { middle - 20.0 });
        ending(ui, empty, round.outcome);
        let number = pos2(slot.center().x, tiles.bottom() - 10.0);
        let ink = if on { TEXT } else { MUTED };
        ui.painter().text(number, Align2::CENTER_CENTER, index + 1, theme::number(12.0), ink);
        focus_ring(ui, &response);
        if response.clicked() {
            actions.push(Action::ShowRound(index));
            replay::reveal(ui);
        }
        response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(words);
    }
    for (part, rounds) in halves(&lobby.rounds).into_iter().enumerate() {
        let won = rounds.iter().filter(|r| r.won).count();
        let name = match (part, rounds[0].attacking) {
            (2, _) => "Overtime",
            (_, true) => "Attacking",
            (_, false) => "Defending",
        };
        let score = format!("{won}\u{2013}{}", rounds.len() - won);
        let galley = {
            let mut job = LayoutJob::simple_singleline(format!("{score}  "), theme::semibold(14.0), TEXT);
            job.append(name, 0.0, TextFormat::simple(theme::body(14.0), SOFT));
            ui.painter().layout_job(job)
        };
        let x = area.left() + step * (HALF * part) as f32 + gap * part as f32 + 4.0;
        // Overtime can be too short for its own words.
        let x = x.min(area.right() - galley.size().x);
        let place = Rect::from_min_size(pos2(x, area.bottom() - 20.0), galley.size());
        ui.painter().galley(place.min, galley, TEXT);
        let words = format!("{name}, {score}");
        ui.interact(place, ui.scope_id().with(("half", part)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (outcome, words) in ENDINGS {
            if lobby.rounds.iter().any(|r| r.outcome == outcome) {
                let (icon, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                ending(ui, icon.center(), outcome);
                ui.label(text(words, theme::body(13.0), MUTED));
                ui.add_space(12.0);
            }
        }
    });
    muted(ui, "Up is a round won, down is a round lost. The number inside is your kills. Pick a round to see it.");
}

const ENDINGS: [(Outcome, &str); 4] = [
    (Outcome::Elimination, "Team eliminated"),
    (Outcome::SpikeDetonated, "Spike exploded"),
    (Outcome::SpikeDefused, "Spike defused"),
    (Outcome::TimeExpired, "Time ran out"),
];

/// Both halves, then all of overtime together.
fn halves(rounds: &[Round]) -> Vec<&[Round]> {
    let (first, rest) = rounds.split_at(HALF.min(rounds.len()));
    let (second, overtime) = rest.split_at(HALF.min(rest.len()));
    [first, second, overtime].into_iter().filter(|part| !part.is_empty()).collect()
}

/// A small sign for how a round ended. The spike is a diamond, as on the map.
fn ending(ui: &Ui, at: Pos2, outcome: Outcome) {
    let line = Stroke::new(1.75, SOFT);
    let painter = ui.painter();
    let diamond =
        |arm: f32| [vec2(0.0, -arm), vec2(arm, 0.0), vec2(0.0, arm), vec2(-arm, 0.0)].map(|v| at + v).to_vec();
    match outcome {
        Outcome::Elimination => {
            painter.line_segment([at - Vec2::splat(4.5), at + Vec2::splat(4.5)], line);
            painter.line_segment([at - vec2(4.5, -4.5), at + vec2(4.5, -4.5)], line);
        }
        Outcome::SpikeDetonated => {
            painter.add(Shape::convex_polygon(diamond(4.0), theme::NOTICE, Stroke::NONE));
            for way in [vec2(1.0, 1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0), vec2(-1.0, -1.0)] {
                painter.line_segment([at + way * 4.0, at + way * 7.0], Stroke::new(1.75, theme::NOTICE));
            }
        }
        Outcome::SpikeDefused => {
            painter.add(Shape::closed_line(diamond(7.5), line));
            painter.line(vec![at + vec2(-2.8, 0.0), at + vec2(-0.7, 2.2), at + vec2(3.0, -2.2)], line);
        }
        Outcome::TimeExpired => {
            painter.circle_stroke(at, 6.5, line);
            painter.line(vec![at - vec2(0.0, 3.8), at, at + vec2(2.8, 1.6)], line);
        }
        Outcome::Unknown => {}
    }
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
                Cell::Player { agent: player.agent.clone(), name: player.name.clone(), you: false, mark: None },
                Cell::Number(kills.to_string()),
                Cell::Number(deaths.to_string()),
                difference,
            ]
        })
        .collect();
    table::show(ui, "duels", &DUELS, None, &rows);
}
