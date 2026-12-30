//! How the player does beside friends who agreed to share.

use aventas_core::api::ApiError;
use aventas_core::model::{Averages, MatchResult, ScoreLine, SharedMatch, Teammate};
use eframe::egui::{
    Align2, Color32, CursorIcon, Frame, Key, Rect, Role, Sense, Stroke, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo,
    lerp, pos2, vec2,
};

use super::riot;
use crate::state::{Action, Data, Mates, Page, View};
use crate::theme::{self, BG, MUTED, NOTICE, SOFT, TEXT};
use crate::widgets::{
    PAGE_TOP, Scene, arrive, display, focus_ring, lane, muted, paint_fitted, primary, quiet, remote, result_color,
    secondary, section, segmented, set, text,
};
use crate::{art, format, stage};

const STAGE: f32 = 620.0;
const ROW: f32 = 68.0;
/// The website's codes are this long.
const CODE: usize = 10;

/// Between looking someone up and the friends already here.
pub(super) fn switcher(ui: &mut Ui, teammates: bool, actions: &mut Vec<Action>) {
    if let Some(wanted) = segmented(ui, teammates, &[(false, "Find a player"), (true, "Teammates")]) {
        actions.push(Action::Go(if wanted { Page::Teammates } else { Page::Players }));
    }
}

pub fn teammates(ui: &mut Ui, data: &Data, view: &mut View, now: i64, actions: &mut Vec<Action>) {
    let shared = data.teammates.data.as_ref().map(|t| t.teammates.as_slice()).unwrap_or_default();
    let picked = shared.iter().find(|mate| view.mates.picked.as_ref() == Some(&mate.id)).or(shared.first());
    let Some(mate) = picked else {
        set(ui, Scene { map: None, agent: Some("Sage") });
        lane(ui, |ui| {
            switcher(ui, true, actions);
            ui.add_space(20.0);
            ui.label(display("Who do you queue with?", (ui.available_width() * 0.105).min(84.0)));
            ui.label(text(
                "Add a friend who uses Aventas and see how you do together, and without them.",
                theme::body(16.0),
                SOFT,
            ));
            ui.add_space(16.0);
            nobody(ui, data, &mut view.mates, now, actions);
        });
        return;
    };
    duo(ui, mate, actions);
    if shared.len() > 1 {
        section(ui, "Your teammates");
        ui.spacing_mut().item_spacing.y = 0.0;
        for other in shared {
            if friend(ui, other, other.id == mate.id) {
                actions.push(Action::PickTeammate(other.id.clone()));
            }
        }
        ui.reset_style();
    }
    section(ui, "Matches together");
    if mate.matches.is_empty() {
        muted(ui, "Ranked matches you play on the same team will be listed here.");
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for game in &mate.matches {
            if shared_match(ui, mate, game, now) {
                actions.push(Action::Go(Page::Match(game.id.clone())));
            }
        }
    });
    section(ui, "Add a teammate");
    let expires = data.teammates.data.as_ref().and_then(|t| t.invite_expires_at);
    add(ui, data, expires, &mut view.mates, now, actions);
    if !sample(data) {
        part(ui, mate, &view.mates, actions);
    }
}

fn sample(data: &Data) -> bool {
    data.profile.data.as_ref().is_some_and(|p| p.meta.is_demo)
}

/// Without a teammate: how to get one, or what has to happen first.
fn nobody(ui: &mut Ui, data: &Data, mates: &mut Mates, now: i64, actions: &mut Vec<Action>) {
    // A website from before teammates doesn't know the address.
    let missing = data.teammates.error == Some(ApiError::NotLaunched);
    let linked = data.riot.data.as_ref().is_some_and(|riot| riot.linked);
    if missing || (data.riot.data.is_some() && !linked) {
        let open = !missing && data.riot.data.as_ref().is_some_and(|riot| riot.available);
        let words = if open {
            "Matches together are found by comparing yours with your friend's, so both of you need to connect VALORANT."
        } else {
            "This needs both of you to connect VALORANT, which opens once Riot approves Aventas Companion."
        };
        ui.label(text(words, theme::body(16.0), TEXT));
        ui.add_space(8.0);
        if !(open && riot::connect(ui, data, actions)) && secondary(ui, "See it with a sample player").clicked() {
            actions.push(Action::ViewSample);
            actions.push(Action::Go(Page::Teammates));
        }
        return;
    }
    remote(ui, &data.teammates, actions, |ui, reply, actions| {
        add(ui, data, reply.invite_expires_at, mates, now, actions);
    });
}

/// Both players on one stage, with what the pair is worth beside them.
fn duo(ui: &mut Ui, mate: &Teammate, actions: &mut Vec<Action>) {
    let window = ui.clip_rect();
    let area = Rect::from_min_size(pos2(window.left(), ui.cursor().top() - PAGE_TOP), vec2(window.width(), STAGE));
    let (page, _) = ui.allocate_exact_size(vec2(ui.available_width(), STAGE - PAGE_TOP), Sense::hover());
    let shown = arrive(ui, ("duo", &mate.id), 0.6);
    let sway = stage::sway(ui);
    let latest = mate.matches.first();
    let agents = [latest.map(|m| m.you.agent.as_str()), latest.map(|m| m.them.agent.as_str())];
    let lights = agents.map(|agent| agent.map_or(SOFT, |agent| art::agent_light(ui, agent)));
    stage::set_light(ui, lights[0]);
    let mut wall = ui.new_child(UiBuilder::new().max_rect(area));
    wall.set_clip_rect(area.intersect(window));
    if let Some(game) = latest {
        art::map_splash(&wall, area.expand(14.0).translate(sway * -6.0), &game.map, 0.into());
        ui.painter().rect_filled(area, 0, BG.gamma_multiply(0.76));
    }
    // The friend stands half a step behind.
    for (index, (along, top, height)) in [(1, (0.87, 96.0, 860.0)), (0, (0.67, 76.0, 940.0))] {
        let x = lerp(area.x_range(), along) + sway.x * (6.0 + 5.0 * index as f32);
        let x = x + (1.0 - shown) * if index == 0 { -50.0 } else { 50.0 };
        stage::glow(&wall, pos2(x, area.top() + 280.0), vec2(area.width() * 0.2, 330.0), lights[index], 0.55 * shown);
        if let Some(agent) = agents[index] {
            art::agent_figure(&wall, area, agent, x, area.top() + top, height, shown);
        }
    }
    stage::motes(&wall, area.with_min_x(area.center().x), lights[1]);
    let words = area.with_max_x(lerp(area.x_range(), 0.62));
    art::wash(ui, words, BG.gamma_multiply(0.96), Color32::TRANSPARENT);
    art::wash_down(ui, area.with_min_y(area.bottom() - 260.0), Color32::TRANSPARENT, BG);

    let top = &mut ui.new_child(UiBuilder::new().max_rect(page));
    switcher(top, true, actions);

    let room = page.width() * 0.5;
    let above = pos2(page.left(), page.top() + 76.0);
    ui.painter().text(above, Align2::LEFT_BOTTOM, "You and", theme::semibold(18.0), SOFT);
    let name = paint_fitted(ui, above, Align2::LEFT_TOP, &mate.name, 88.0, room, TEXT);
    let games = mate.you.games;
    let line = match games {
        0 => "No ranked match on the same team yet.".into(),
        1 => "1 ranked match on the same team.".into(),
        _ => format!("{games} ranked matches on the same team, {} of them won.", mate.you.wins),
    };
    let under = name.left_bottom() + vec2(0.0, 2.0);
    let line = ui.painter().text(under, Align2::LEFT_TOP, line, theme::body(16.0), SOFT);
    if games == 0 {
        return;
    }

    type Measure = (&'static str, fn(&Averages) -> f64, fn(f64) -> String);
    let measures: [Measure; 4] = [
        ("Your win rate", |a| f64::from(a.wins) / f64::from(a.games.max(1)) * 100.0, format::percent),
        ("Your K/D", |a| a.kd, format::ratio),
        ("Your combat score", |a| a.acs, format::int),
        ("Your damage per round", |a| a.adr, format::int),
    ];
    let (together, apart) = (page.left() + 190.0, page.left() + 330.0);
    let head = line.bottom() + 40.0;
    for (x, label) in [(together, "Together"), (apart, "Without them")] {
        ui.painter().text(pos2(x, head), Align2::LEFT_BOTTOM, label, theme::semibold(14.0), SOFT);
    }
    let step = ((page.bottom() - 16.0 - head) / measures.len() as f32).min(66.0);
    for (index, (label, value, show)) in measures.into_iter().enumerate() {
        let row = Rect::from_min_size(pos2(page.left(), head + step * index as f32), vec2(room, step));
        let y = row.center().y;
        ui.painter().hline(row.left()..=(apart + 110.0), row.top() + 3.0, Stroke::new(1.0, theme::EDGE));
        ui.painter().text(pos2(row.left(), y), Align2::LEFT_CENTER, label, theme::body(14.0), SOFT);
        let with = show(value(&mate.you));
        let without = if mate.without.games == 0 { "\u{2013}".into() } else { show(value(&mate.without)) };
        let better = mate.without.games == 0 || value(&mate.you) >= value(&mate.without) || with == without;
        let ink = if better { TEXT } else { MUTED };
        paint_fitted(ui, pos2(together, y), Align2::LEFT_CENTER, &with, 40.0, 126.0, ink);
        let ink = if better && with != without { MUTED } else { TEXT };
        paint_fitted(ui, pos2(apart, y), Align2::LEFT_CENTER, &without, 28.0, 110.0, ink);
        ui.interact(row, ui.scope_id().with(("measure", index)), Sense::hover()).widget_info(|| {
            WidgetInfo::labeled(Role::Label, true, format!("{label}: {with} together, {without} without them"))
        });
    }
}

fn friend(ui: &mut Ui, mate: &Teammate, picked: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::click());
    let games = match mate.you.games {
        1 => "1 match together".into(),
        count => format!("{count} matches together"),
    };
    response
        .widget_info(|| WidgetInfo::selected(Role::Button, true, picked, format!("Teammate {}, {games}", mate.name)));
    let hot = response.hovered() || response.has_focus();
    let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot || picked);
    let light = mate.matches.first().map_or(SOFT, |m| art::agent_light(ui, &m.them.agent));
    art::wash(ui, rect, light.gamma_multiply(0.24 * near), Color32::TRANSPARENT);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, Color32::from_white_alpha(18)));
    let face = Rect::from_center_size(pos2(rect.left() + 34.0, rect.center().y), Vec2::splat(44.0));
    if let Some(game) = mate.matches.first() {
        art::agent_icon(ui, face, &game.them.agent);
    }
    let at = pos2(face.right() + 14.0, rect.center().y);
    let name = paint_fitted(ui, at, Align2::LEFT_CENTER, &mate.name, 26.0, rect.width() * 0.4, TEXT);
    if let Some(tagline) = &mate.tagline {
        let at = name.right_center() + vec2(8.0, 2.0);
        ui.painter().text(at, Align2::LEFT_CENTER, format!("#{tagline}"), theme::body(14.0), SOFT);
    }
    let at = pos2(rect.right() - 14.0, rect.center().y);
    ui.painter().text(at, Align2::RIGHT_CENTER, games, theme::medium(14.0), if picked { TEXT } else { SOFT });
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn shared_match(ui: &mut Ui, mate: &Teammate, game: &SharedMatch, now: i64) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let score = format!("{}\u{2013}{}", game.rounds_won, game.rounds_lost);
    let kda = |line: &ScoreLine| format!("{}/{}/{}", line.kills, line.deaths, line.assists);
    let (yours, theirs) = (kda(&game.you), kda(&game.them));
    response.widget_info(|| {
        let result = format::result(game.result);
        let words = format!(
            "Match {result} on {}, {score}. You as {}, {yours}. {} as {}, {theirs}",
            game.map, game.you.agent, mate.name, game.them.agent
        );
        WidgetInfo::labeled(Role::Button, true, words)
    });
    if !ui.is_rect_visible(rect) {
        return response.clicked();
    }
    let hot = response.hovered() || response.has_focus();
    let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot);
    let light = art::agent_light(ui, &game.you.agent);
    art::wash(ui, rect, light.gamma_multiply(0.26 * near), Color32::TRANSPARENT);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, Color32::from_white_alpha(18)));
    let ink = if game.result == MatchResult::Other { TEXT } else { result_color(game.result) };
    let at = pos2(rect.left() + 14.0 + 8.0 * near, rect.center().y);
    paint_fitted(ui, at, Align2::LEFT_CENTER, &score, 32.0, 110.0, ink);
    let at = pos2(rect.left() + 142.0, rect.center().y);
    ui.painter().text(at, Align2::LEFT_BOTTOM, &game.map, theme::semibold(16.0), TEXT);
    let when = format::recent(game.played_at, now);
    ui.painter().text(at + vec2(0.0, 2.0), Align2::LEFT_TOP, when, theme::body(13.0), SOFT);
    for (along, who, line, kda) in [(0.42, "You", &game.you, yours), (0.71, mate.name.as_str(), &game.them, theirs)] {
        let left = lerp(rect.x_range(), along);
        let face = Rect::from_center_size(pos2(left + 22.0, rect.center().y), Vec2::splat(44.0));
        art::agent_icon(ui, face, &line.agent);
        let at = pos2(face.right() + 12.0, rect.center().y);
        let clip = rect.with_max_x(lerp(rect.x_range(), along + 0.28));
        let ink = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
        ink.text(at, Align2::LEFT_BOTTOM, kda, theme::number(16.0), TEXT);
        let words = format!("{who}, {} combat score", format::int(line.acs));
        ink.text(at + vec2(0.0, 2.0), Align2::LEFT_TOP, words, theme::body(13.0), SOFT);
    }
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Two ways to pair up: hand out a code, or enter a friend's.
fn add(ui: &mut Ui, data: &Data, expires: Option<i64>, mates: &mut Mates, now: i64, actions: &mut Vec<Action>) {
    if sample(data) {
        muted(ui, "Sign in and connect VALORANT to add your own friends.");
        return;
    }
    muted(ui, "You'll see each other's Riot ID and results in matches you played together. Either of you can stop.");
    ui.add_space(8.0);
    if let Some(invite) = &mates.invite {
        let (first, second) = invite.code.split_at(invite.code.len() / 2);
        let spaced = format!("{first} {second}");
        ui.horizontal(|ui| {
            ui.label(display(spaced.clone(), 40.0));
            ui.add_space(8.0);
            if secondary(ui, "Copy code").clicked() {
                ui.ctx().copy_text(spaced);
                mates.note = Some("Copied.".into());
            }
        });
        muted(ui, format!("Send it to one friend. It works once, until {}.", format::date(invite.expires_at, now)));
    } else {
        ui.add_enabled_ui(!mates.waiting, |ui| {
            if primary(ui, "Make an invite code").clicked() {
                actions.push(Action::MakeInvite);
            }
        });
        if let Some(expires) = expires.filter(|at| *at > now) {
            let until = format::date(expires, now);
            muted(ui, format!("Your last code works until {until}. A new one replaces it."));
        }
    }
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        let field = ui.add(
            TextEdit::singleline(&mut mates.code)
                .font(theme::semibold(20.0))
                .hint_text(text("A friend's code", theme::body(18.0), MUTED))
                .char_limit(CODE + 4)
                .desired_width(240.0)
                .background_color(Color32::TRANSPARENT)
                .frame(Frame::NONE)
                .margin(vec2(2.0, 10.0)),
        );
        let line = Stroke::new(2.0, if field.has_focus() { stage::light(ui) } else { SOFT });
        ui.painter().hline(field.rect.x_range(), field.rect.bottom(), line);
        ui.add_space(8.0);
        let ready = !mates.waiting && mates.code.chars().filter(char::is_ascii_alphanumeric).count() == CODE;
        let clicked = ui.add_enabled_ui(ready, |ui| secondary(ui, "Add teammate")).inner.clicked();
        if ready && (clicked || (field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))) {
            actions.push(Action::JoinTeammate);
        }
    });
    if let Some(note) = &mates.note {
        ui.label(text(note, theme::body(14.0), NOTICE));
    }
}

fn part(ui: &mut Ui, mate: &Teammate, mates: &Mates, actions: &mut Vec<Action>) {
    ui.add_space(28.0);
    if !mates.parting {
        if quiet(ui, &format!("Stop sharing with {}", mate.name)).clicked() {
            actions.push(Action::AskToPart(true));
        }
        return;
    }
    muted(ui, format!("You and {} will no longer see each other here. Nobody is told.", mate.name));
    ui.add_enabled_ui(!mates.waiting, |ui| {
        ui.horizontal(|ui| {
            if secondary(ui, "Stop sharing").clicked() {
                actions.push(Action::RemoveTeammate(mate.id.clone()));
            }
            if quiet(ui, "Keep sharing").clicked() {
                actions.push(Action::AskToPart(false));
            }
        });
    });
}
