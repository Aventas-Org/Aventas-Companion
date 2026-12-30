//! Where the member kills and dies on one map, across matches.

use aventas_core::combat::{Area, Combat, Duel, areas};
use aventas_core::rounds::Point;
use eframe::egui::{
    Align, Align2, Color32, CursorIcon, Layout, Pos2, Rect, Role, Sense, Stroke, Ui, UiBuilder, Vec2, WidgetInfo, pos2,
    vec2,
};

use super::replay::{fallen, label};
use super::weapons::{covered, no_rounds};
use crate::art::{self, Found, Plan};
use crate::state::{Action, Fights, Outcomes, Page};
use crate::theme::{self, BG, CARD, HOVER, LOSS, MUTED, PANEL, SOFT, TEXT, WIN};
use crate::widgets::{display, focus_ring, muted, segmented, text};

/// How close the pointer has to be to a mark.
const REACH: f32 = 12.0;

const OUTCOMES: [(Outcomes, &str); 3] =
    [(Outcomes::Both, "Kills and deaths"), (Outcomes::Kills, "Kills"), (Outcomes::Deaths, "Deaths")];
const SIDES: [(Option<bool>, &str); 3] = [(None, "Both sides"), (Some(true), "Attacking"), (Some(false), "Defending")];

pub fn fights(ui: &mut Ui, combat: &Combat, map: &str, view: Fights, actions: &mut Vec<Action>) {
    if combat.duels.is_empty() {
        no_rounds(ui, combat, "No kills or deaths to show yet", Page::Maps, actions);
        return;
    }
    let mut next = view;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        if let Some(outcomes) = segmented(ui, view.outcomes, &OUTCOMES) {
            next.outcomes = outcomes;
        }
        if let Some(side) = segmented(ui, view.attacking, &SIDES) {
            next.attacking = side;
        }
    });
    if next != view {
        actions.push(Action::ShowFights(next));
    }
    ui.add_space(12.0);
    let duels: Vec<&Duel> = combat
        .duels
        .iter()
        .filter(|d| d.map == map && d.here.is_some() && view.attacking.is_none_or(|side| side == d.attacking))
        .collect();
    let gap = 36.0;
    let size = ((ui.available_width() - gap) * 0.54).clamp(380.0, 720.0).floor();
    let side = (ui.available_width() - gap - size).min(640.0);
    let plan = art::map_plan(ui, map);
    let parts = match &plan {
        Found::Yes(plan) => areas(duels.iter().copied(), &plan.map),
        _ => vec![],
    };
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let (area, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        ui.add_space(gap);
        let list = ui.allocate_ui_with_layout(vec2(side, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(side);
            summary(ui, &duels, &parts, map)
        });
        match plan {
            Found::Yes(plan) => board(ui, area, &plan, &duels, view, list.inner, actions),
            found => {
                ui.painter().rect_filled(area, CARD, PANEL);
                let words = match found {
                    Found::Soon => "Loading the map",
                    _ => "The map couldn't be loaded. Check your connection.",
                };
                ui.painter().text(area.center(), Align2::CENTER_CENTER, words, theme::body(14.0), MUTED);
            }
        }
    });
    ui.add_space(8.0);
    muted(ui, "Each mark is where you stood. Point at one to see the fight, and pick it to open that round.");
    covered(ui, combat);
}

/// `part` is the part of the map to pick out.
fn board(
    ui: &mut Ui,
    area: Rect,
    plan: &Plan,
    duels: &[&Duel],
    view: Fights,
    part: Option<String>,
    actions: &mut Vec<Action>,
) {
    ui.painter().rect_filled(area, CARD, PANEL);
    let response = ui.interact(area, ui.scope_id().with("fights"), Sense::click());
    let ground = area.shrink(10.0);
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(area));
    ui.set_clip_rect(area.shrink(1.0).intersect(ui.clip_rect()));
    plan.paint(ui, ground);
    let on = |p: Point| {
        let spot = plan.map.locate(p.x, p.y);
        ground.min + vec2(spot[0], spot[1]) * ground.size()
    };
    for (letter, middle) in &plan.sites {
        let at = ground.min + vec2(middle[0], middle[1]) * ground.size();
        let ink = TEXT.gamma_multiply(0.38);
        ui.painter().text(at, Align2::CENTER_CENTER, letter, theme::semibold(28.0), ink);
    }
    let marks: Vec<(&Duel, Pos2)> = duels
        .iter()
        .filter(|d| match view.outcomes {
            Outcomes::Both => true,
            Outcomes::Kills => d.won,
            Outcomes::Deaths => !d.won,
        })
        .filter_map(|d| Some((*d, on(d.here?))))
        .collect();
    let words = format!("{} kills and deaths on the map", marks.len());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &words));
    let chosen = |duel: &Duel| {
        let here = duel.here.and_then(|p| plan.map.nearest(plan.map.locate(p.x, p.y)));
        part.is_none() || here == part.as_deref()
    };
    // Busy ground builds up under the marks.
    for (duel, at) in &marks {
        let color = if duel.won { WIN } else { LOSS };
        let strength = if chosen(duel) { 0.07 } else { 0.02 };
        for reach in [24.0, 15.0] {
            ui.painter().circle_filled(*at, reach, color.gamma_multiply(strength));
        }
    }
    let pointer = response.hover_pos();
    let near = pointer.and_then(|pointer| {
        let close = marks.iter().filter(|(_, at)| at.distance(pointer) < REACH);
        close.min_by(|a, b| a.1.distance(pointer).total_cmp(&b.1.distance(pointer)))
    });
    for (duel, at) in &marks {
        let picked = near.is_some_and(|(found, _)| std::ptr::eq(*found, *duel));
        let faded = (near.is_some() && !picked) || !chosen(duel);
        mark(ui, *at, duel.won, if picked { 1.5 } else { 1.0 }, if faded { 0.3 } else { 1.0 });
    }
    let Some((duel, at)) = near else { return };
    let color = if duel.won { WIN } else { LOSS };
    if let Some(there) = duel.there.map(on) {
        ui.painter().line_segment([*at, there], Stroke::new(4.0, BG.gamma_multiply(0.7)));
        ui.painter().line_segment([*at, there], Stroke::new(1.5, color));
        let face = Rect::from_center_size(there, Vec2::splat(28.0));
        art::agent_icon(ui, face, &duel.rival);
        ui.painter().circle_stroke(there, 15.0, Stroke::new(2.0, if duel.won { LOSS } else { WIN }));
        mark(ui, *at, duel.won, 1.5, 1.0);
    }
    let far = duel.metres().map(|m| format!(", {m:.0} m")).unwrap_or_default();
    let words = if duel.won {
        format!("You killed {} with {}{far}", duel.rival, duel.weapon)
    } else {
        format!("{} killed you with {}{far}", duel.rival, duel.weapon)
    };
    label(ui, area, *at + vec2(0.0, 24.0), &words, (13.0, TEXT, 0.92), &mut Vec::new(), true);
    if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        actions.push(Action::Go(Page::Match(duel.game.clone())));
        actions.push(Action::ShowRound(duel.round));
    }
}

/// Kills are dots and deaths are crosses, so colour isn't the only difference.
fn mark(ui: &Ui, at: Pos2, won: bool, size: f32, opacity: f32) {
    if won {
        ui.painter().circle(at, 4.5 * size, WIN.gamma_multiply(opacity), Stroke::new(1.5, BG.gamma_multiply(opacity)));
    } else if opacity < 1.0 {
        let (arm, line) = (Vec2::splat(4.0 * size), Stroke::new(2.0, LOSS.gamma_multiply(opacity)));
        ui.painter().line_segment([at - arm, at + arm], line);
        ui.painter().line_segment([at - vec2(arm.x, -arm.y), at + vec2(arm.x, -arm.y)], line);
    } else {
        fallen(ui, at, 4.0 * size, LOSS);
    }
}

/// What the map comes to, part by part. Returns the part being pointed at.
fn summary(ui: &mut Ui, duels: &[&Duel], parts: &[Area], map: &str) -> Option<String> {
    let kills = duels.iter().filter(|d| d.won).count();
    let deaths = duels.len() - kills;
    ui.label(display(format!("{kills} kills, {deaths} deaths"), 34.0));
    if duels.is_empty() {
        muted(ui, format!("Nothing on {map} in these matches."));
        return None;
    }
    // Two or three fights say little about a place.
    let telling = || parts.iter().filter(|p| p.kills + p.deaths >= 5);
    let lead = |p: &Area| i64::from(p.kills) - i64::from(p.deaths);
    let best = telling().max_by_key(|p| lead(p)).filter(|p| lead(p) > 0);
    let worst = telling().min_by_key(|p| lead(p)).filter(|p| lead(p) < 0);
    let mut line = |words: String| ui.label(text(words, theme::body(15.0), SOFT));
    if let Some(p) = best {
        line(format!("You do best at {}: {} kills and {} deaths.", p.name, p.kills, p.deaths));
    }
    if let Some(p) = worst {
        line(format!("{} costs you most: {} kills and {} deaths.", p.name, p.kills, p.deaths));
    }
    ui.add_space(14.0);
    let most = parts.iter().map(|p| p.kills.max(p.deaths)).max().unwrap_or(1).max(1) as f32;
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut pointed = None;
    for part in parts.iter().take(10) {
        let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
        let words = format!("{}: {} kills, {} deaths", part.name, part.kills, part.deaths);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
        if response.hovered() || response.has_focus() {
            ui.painter().rect_filled(row, theme::RADIUS, HOVER);
            pointed = Some(part.name.clone());
        }
        let painter = ui.painter();
        let middle = row.left() + row.width() * 0.66;
        let reach = row.width() * 0.34 - 44.0;
        painter.text(row.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, &part.name, theme::medium(14.0), TEXT);
        for (count, way, color) in [(part.kills, -1.0, WIN), (part.deaths, 1.0, LOSS)] {
            let start = middle + way * 2.0;
            let tip = start + way * (reach * count as f32 / most).max(if count > 0 { 3.0 } else { 0.0 });
            let bar = Rect::from_two_pos(pos2(start, row.center().y - 5.0), pos2(tip, row.center().y + 5.0));
            painter.rect_filled(bar, 3, color);
            let align = if way < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
            let ink = if count > 0 { TEXT } else { Color32::from_white_alpha(90) };
            painter.text(pos2(tip + way * 8.0, row.center().y), align, count, theme::number(13.0), ink);
        }
        focus_ring(ui, &response);
    }
    pointed
}
