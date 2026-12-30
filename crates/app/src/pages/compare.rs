use aventas_core::model::{Breakdown, RankRef, Statistics};
use aventas_core::rank;
use eframe::egui::{Align2, Color32, Rect, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2};

use super::breakdown::{Kind, posters};
use crate::state::{Action, Data, Page};
use crate::theme::{self, BG, MUTED, SOFT, TEXT};
use crate::widgets::{PAGE_TOP, arrive, message, paint_fitted, remote, secondary, section, text};
use crate::{art, format, stage};

const STAGE: f32 = 560.0;

struct Side<'a> {
    name: String,
    rank: &'a RankRef,
    map: Option<&'a str>,
    agent: Option<&'a str>,
}

pub fn compare(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    let corner = Rect::from_min_size(ui.cursor().min, vec2(220.0, 38.0));
    remote(ui, &data.player, actions, |ui, found, actions| {
        remote(ui, &data.dashboard, actions, |ui, me, _| {
            let them = &found.player;
            let theirs = them.statistics.as_ref().filter(|s| s.games > 0);
            let (Some(theirs), true) = (theirs, me.statistics.games > 0) else {
                let who = if theirs.is_none() { them.summary.riot_id.as_str() } else { "You" };
                let verb = if theirs.is_none() { "has" } else { "have" };
                message(
                    ui,
                    "Nothing to compare yet",
                    &format!("{who} {verb} no recorded competitive matches."),
                    |_| {},
                );
                return;
            };
            let first = |rows: &[Breakdown]| rows.first().map(|r| r.name.clone());
            let (my_map, my_agent) = (first(&me.maps), first(&me.agents));
            let (their_map, their_agent) = (first(&them.top_maps), first(&them.top_agents));
            let sides = [
                Side {
                    name: me.player.riot_id.clone(),
                    rank: &me.player.current_rank,
                    map: my_map.as_deref(),
                    agent: my_agent.as_deref(),
                },
                Side {
                    name: them.summary.riot_id.clone(),
                    rank: &them.summary.current_rank,
                    map: their_map.as_deref(),
                    agent: their_agent.as_deref(),
                },
            ];
            face_off(ui, &sides, &me.statistics, theirs);
            ui.label(text(
                format!("Across {} of your competitive matches and {} of theirs.", me.statistics.games, theirs.games),
                theme::body(14.0),
                SOFT,
            ));
            let whose = format!("{}'s most played", sides[1].name);
            for (heading, agents, maps) in
                [("Your most played", &me.agents, &me.maps), (whose.as_str(), &them.top_agents, &them.top_maps)]
            {
                section(ui, heading);
                posters(ui, Kind::Agent, agents, false);
                ui.add_space(4.0);
                posters(ui, Kind::Map, maps, false);
            }
        });
    });
    // Last, so it lies on top of the scene.
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(corner));
    ui.painter().rect_filled(corner.with_max_x(corner.left() + 127.0), theme::PILL, BG.gamma_multiply(0.8));
    if let Page::Player(handle) = back_to(data)
        && secondary(ui, "Back to profile").clicked()
    {
        actions.push(Action::Go(Page::Player(handle)));
    }
}

fn back_to(data: &Data) -> Page {
    data.player.data.as_ref().map_or(Page::Players, |p| Page::Player(p.player.summary.handle.clone()))
}

type Metric = (&'static str, fn(&Statistics) -> f64, fn(f64) -> String);

/// Both players from edge to edge, each in their own agent's light, with every
/// measure between them and the better side of it lit.
fn face_off(ui: &mut Ui, sides: &[Side; 2], mine: &Statistics, theirs: &Statistics) {
    let window = ui.clip_rect();
    let (page, _) = ui.allocate_exact_size(vec2(ui.available_width(), STAGE), Sense::hover());
    let area = Rect::from_x_y_ranges(window.x_range(), (page.top() - PAGE_TOP)..=page.bottom());
    let sway = stage::sway(ui);
    let shown = arrive(ui, ("face-off", &sides[1].name), 0.6);
    let lights = [0, 1].map(|side| sides[side].agent.map_or(SOFT, |agent| art::agent_light(ui, agent)));
    let middle = page.center().x;
    for (index, side) in sides.iter().enumerate() {
        let way = if index == 0 { -1.0 } else { 1.0 };
        let half = if index == 0 { area.with_max_x(middle) } else { area.with_min_x(middle) };
        let mut lit = ui.new_child(UiBuilder::new().max_rect(half));
        lit.set_clip_rect(half.intersect(window));
        art::map_splash(&lit, half.expand(14.0).translate(sway * -6.0), side.map.unwrap_or_default(), 0.into());
        ui.painter().rect_filled(half, 0, BG.gamma_multiply(0.78));
        let x = middle + way * (page.width() * 0.33 + (1.0 - shown) * 70.0) + sway.x * 9.0;
        let source = pos2(x, area.top() + 270.0);
        stage::glow(&lit, source, vec2(half.width() * 0.72, 400.0), lights[index], 0.6 * shown);
        if let Some(agent) = side.agent {
            art::agent_figure(&lit, half, agent, x, area.top() + 84.0, 860.0, shown);
        }
    }
    art::wash_down(ui, area.with_min_y(area.bottom() - 330.0), Color32::TRANSPARENT, BG);
    // Dark behind the figures, so both sides read.
    let column = 250.0;
    let clear = Color32::TRANSPARENT;
    let shade = BG.gamma_multiply(0.86);
    art::wash(ui, Rect::from_x_y_ranges((middle - column)..=middle, area.y_range()), clear, shade);
    art::wash(ui, Rect::from_x_y_ranges(middle..=(middle + column), area.y_range()), shade, clear);

    for (index, side) in sides.iter().enumerate() {
        let left = index == 0;
        let x = if left { page.left() } else { page.right() };
        let align = |bottom: bool| match (left, bottom) {
            (true, true) => Align2::LEFT_BOTTOM,
            (true, false) => Align2::LEFT_CENTER,
            (false, true) => Align2::RIGHT_BOTTOM,
            (false, false) => Align2::RIGHT_CENTER,
        };
        let y = page.bottom() - 26.0;
        let emblem = pos2(if left { x + 24.0 } else { x - 24.0 }, y);
        let drawn = art::rank_emblem(ui, Rect::from_center_size(emblem, Vec2::splat(48.0)), side.rank);
        let shift = if !drawn {
            0.0
        } else if left {
            58.0
        } else {
            -58.0
        };
        let label = format!("{}, {} RR", rank::label(side.rank), side.rank.rr);
        ui.painter().text(pos2(x + shift, y), align(false), &label, theme::semibold(16.0), TEXT);
        let base = pos2(x, y - 28.0);
        let name = paint_fitted(ui, base, align(true), &side.name, 76.0, page.width() * 0.34, TEXT);
        let you = if left { "You" } else { "Them" };
        let above = pos2(x, name.top() + 4.0);
        ui.painter().text(above, align(true), you, theme::semibold(16.0), lights[index]);
        let place = Rect::from_two_pos(pos2(x, y + 24.0), pos2(x + if left { 300.0 } else { -300.0 }, name.top()));
        ui.interact(place, ui.scope_id().with(("side", index)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{}: {label}", side.name)));
    }

    let metrics: [Metric; 5] = [
        ("Win rate", |s| s.win_rate, format::percent),
        ("K/D", |s| s.kd, format::ratio),
        ("Combat score", |s| s.acs, format::int),
        ("Damage per round", |s| s.adr, format::int),
        ("Headshots", |s| s.headshot_percent, format::percent),
    ];
    let top = page.top() + 44.0;
    let step = (page.bottom() - top) / metrics.len() as f32;
    for (index, (label, value, show)) in metrics.into_iter().enumerate() {
        let (a, b) = (value(mine), value(theirs));
        // Equal once rounded means neither is ahead.
        let level = show(a) == show(b);
        let row = Rect::from_min_size(pos2(middle - 210.0, top + step * index as f32), vec2(420.0, step));
        let y = row.center().y;
        ui.painter().text(pos2(middle, y), Align2::CENTER_CENTER, label, theme::body(14.0), SOFT);
        for (value, way, ahead, light) in [(a, -1.0, a > b, lights[0]), (b, 1.0, b > a, lights[1])] {
            let align = if way < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
            let won = ahead && !level;
            let ink = if won || level { TEXT } else { MUTED };
            let size = if won { 48.0 } else { 34.0 };
            let place = paint_fitted(ui, pos2(middle + way * 84.0, y), align, &show(value), size, 130.0, ink);
            if won {
                let line =
                    Rect::from_center_size(pos2(place.center().x, place.bottom() + 1.0), vec2(place.width(), 3.0));
                ui.painter().rect_filled(line, 2, light);
            }
        }
        let spoken = format!("{label}: you {}, {} {}", show(a), sides[1].name, show(b));
        ui.interact(row, ui.scope_id().with(("measure", index)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    }
}
