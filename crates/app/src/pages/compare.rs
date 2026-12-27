use aventas_core::model::{Breakdown, RankRef, Statistics};
use aventas_core::rank;
use eframe::egui::{Align2, Color32, CornerRadius, Rect, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2};

use super::overview::top;
use crate::state::{Action, Data, Page};
use crate::theme::{self, BG, EDGE, GOLD, MUTED, TEXT};
use crate::widgets::{message, muted, quiet, remote, section};
use crate::{art, format};

const STAGE: f32 = 240.0;

struct Side<'a> {
    name: String,
    rank: &'a RankRef,
    map: Option<&'a str>,
    agent: Option<&'a str>,
}

pub fn compare(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    if let Page::Player(handle) = back_to(data)
        && quiet(ui, "Back to profile").clicked()
    {
        actions.push(Action::Go(Page::Player(handle)));
    }
    ui.add_space(4.0);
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
            stage(ui, &sides);
            ui.add_space(8.0);
            figures(ui, &me.statistics, theirs, &sides[1].name);
            muted(
                ui,
                format!("Across {} of your competitive matches and {} of theirs.", me.statistics.games, theirs.games),
            );
            ui.spacing_mut().item_spacing.x = 48.0;
            ui.columns(2, |columns| {
                let theirs = format!("{}'s most played", sides[1].name);
                let picks =
                    [("Your most played", &me.agents, &me.maps), (theirs.as_str(), &them.top_agents, &them.top_maps)];
                for (ui, (heading, agents, maps)) in columns.iter_mut().zip(picks) {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    section(ui, heading);
                    top(ui, &agents[..agents.len().min(3)], art::agent_icon, Vec2::splat(28.0));
                    ui.add_space(8.0);
                    let strip = |ui: &Ui, rect: Rect, name: &str| _ = art::map_strip(ui, rect, name, 4.into());
                    top(ui, &maps[..maps.len().min(3)], strip, vec2(48.0, 28.0));
                }
            });
            muted(ui, "Bars show win rate.");
        });
    });
}

fn back_to(data: &Data) -> Page {
    data.player.data.as_ref().map_or(Page::Players, |p| Page::Player(p.player.summary.handle.clone()))
}

/// Both players facing the middle, each in front of their own map.
fn stage(ui: &mut Ui, sides: &[Side; 2]) {
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), STAGE), Sense::hover());
    let r = theme::RADIUS;
    for (index, side) in sides.iter().enumerate() {
        let mine = index == 0;
        let half = if mine { area.with_max_x(area.center().x - 2.0) } else { area.with_min_x(area.center().x + 2.0) };
        let corners = if mine { CornerRadius { ne: 0, se: 0, ..r } } else { CornerRadius { nw: 0, sw: 0, ..r } };
        art::map_splash(ui, half, side.map.unwrap_or_default(), corners);
        ui.painter().rect_filled(half, corners, BG.gamma_multiply(0.45));
        let (dark, clear) = (BG.gamma_multiply(0.9), Color32::TRANSPARENT);
        let (from, to) = if mine { (dark, clear) } else { (clear, dark) };
        art::wash(ui, half, from, to);
        let figure = if mine {
            Rect::from_min_max(pos2(half.right() - 250.0, half.top() + 10.0), half.max)
        } else {
            Rect::from_min_max(half.min + vec2(0.0, 10.0), pos2(half.left() + 250.0, half.bottom()))
        };
        if let Some(agent) = side.agent {
            art::agent_portrait(ui, figure, agent, 1.6, CornerRadius::ZERO);
        }
        let (x, align) =
            if mine { (half.left() + 24.0, Align2::LEFT_CENTER) } else { (half.right() - 24.0, Align2::RIGHT_CENTER) };
        let painter = ui.painter().with_clip_rect(half);
        let y = half.top() + 78.0;
        painter.text(pos2(x, y), align, &side.name, theme::semibold(32.0), TEXT);
        painter.text(pos2(x, y - 32.0), align, if mine { "You" } else { "Them" }, theme::body(14.0), TEXT);
        let label = format!("{}, {} RR", rank::label(side.rank), side.rank.rr);
        let emblem = if mine { x + 18.0 } else { x - 18.0 };
        let drawn = art::rank_emblem(ui, Rect::from_center_size(pos2(emblem, y + 42.0), Vec2::splat(36.0)), side.rank);
        let shift = if !drawn {
            0.0
        } else if mine {
            46.0
        } else {
            -46.0
        };
        painter.text(pos2(x + shift, y + 42.0), align, &label, theme::medium(16.0), TEXT);
        ui.interact(half, ui.scope_id().with(("side", index)), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{}: {label}", side.name)));
    }
}

type Metric = (&'static str, fn(&Statistics) -> f64, fn(f64) -> String);

/// One line per measure, with bars growing out from the middle. Bars start at
/// zero, so their lengths compare fairly.
fn figures(ui: &mut Ui, mine: &Statistics, theirs: &Statistics, name: &str) {
    let metrics: [Metric; 5] = [
        ("Win rate", |s| s.win_rate, format::percent),
        ("K/D", |s| s.kd, format::ratio),
        ("Combat score", |s| s.acs, format::int),
        ("Damage per round", |s| s.adr, format::int),
        ("Headshots", |s| s.headshot_percent, format::percent),
    ];
    for (label, value, show) in metrics {
        let (a, b) = (value(mine), value(theirs));
        let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Label, true, format!("{label}: you {}, {name} {}", show(a), show(b)))
        });
        let ui = &ui.new_child(UiBuilder::new().max_rect(row));
        let (painter, y) = (ui.painter(), row.center().y);
        painter.text(row.center(), Align2::CENTER_CENTER, label, theme::body(14.0), MUTED);
        let longest = a.max(b).max(f64::EPSILON);
        // Equal once rounded means neither is ahead.
        let level = show(a) == show(b);
        let reach = row.width() / 2.0 - 80.0 - 70.0;
        for (value, side, ahead) in [(a, -1.0, a > b), (b, 1.0, b > a)] {
            let start = row.center().x + side * 80.0;
            let end = start + side * reach * (value / longest) as f32;
            let bar = Rect::from_two_pos(pos2(start, y - 4.0), pos2(end, y + 4.0));
            painter.rect_filled(bar, CornerRadius::same(3), if side < 0.0 { GOLD } else { EDGE });
            let align = if side < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
            let color = if ahead || level { TEXT } else { MUTED };
            painter.text(pos2(end + side * 12.0, y), align, show(value), theme::number(18.0), color);
        }
    }
}
