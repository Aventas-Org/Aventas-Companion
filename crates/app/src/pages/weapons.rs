use aventas_core::combat::{Combat, WeaponStats};
use eframe::egui::{
    Align, Align2, Color32, CursorIcon, Layout, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    WidgetInfo, lerp, pos2, vec2,
};

use crate::state::{Action, Data, Page, View};
use crate::table::{self, Cell, left, right};
use crate::theme::{self, BG, SOFT, TEXT};
use crate::widgets::{
    PAGE_TOP, Scene, arrive, focus_ring, message, muted, paint_display, paint_fitted, period_picker, quiet, remote,
    secondary, section, set,
};
use crate::{art, format, stage};

const STAGE: f32 = 640.0;
const LINE_UP: f32 = 150.0;

fn metres(weapon: &WeaponStats) -> String {
    weapon.metres.map_or("\u{2013}".into(), |m| format!("{m:.0} m"))
}

pub fn weapons(ui: &mut Ui, data: &Data, view: &View, actions: &mut Vec<Action>) {
    let empty = data.combat.data.as_ref().is_none_or(|c| c.duels.is_empty());
    if empty {
        ui.horizontal(|ui| period_picker(ui, view.period, actions));
    }
    remote(ui, &data.combat, actions, |ui, combat, actions| {
        if combat.duels.is_empty() {
            set(ui, Scene::default());
            no_rounds(ui, combat, "No weapon stats yet", Page::Weapons, actions);
            return;
        }
        let all = combat.weapons();
        on_stage(ui, combat, &all, view, actions);
        section(ui, "Side by side");
        side_by_side(ui, &all, combat);
    });
}

/// Said wherever a page needs what happened inside matches and has none of it.
pub(super) fn no_rounds(ui: &mut Ui, combat: &Combat, heading: &str, page: Page, actions: &mut Vec<Action>) {
    let words = if combat.matches > 0 && combat.known > 0 {
        "Nobody was killed in these matches. Pick a longer period."
    } else {
        "These come from the rounds of each match. Riot has to approve Aventas before we can read them, and they \
         appear here once it does."
    };
    message(ui, heading, words, |ui| {
        if secondary(ui, "See it with a sample player").clicked() {
            actions.push(Action::ViewSample);
            actions.push(Action::Go(page));
        }
    });
}

/// Says when only some matches have their rounds.
pub(super) fn covered(ui: &mut Ui, combat: &Combat) {
    if combat.known < combat.matches {
        muted(ui, format!("From the {} of {} matches whose rounds we have.", combat.known, combat.matches));
    }
}

fn on_stage(ui: &mut Ui, combat: &Combat, all: &[WeaponStats], view: &View, actions: &mut Vec<Action>) {
    let Some(star) = all.iter().find(|w| Some(&w.name) == view.weapon.as_ref()).or(all.first()) else { return };
    let window = ui.clip_rect();
    let area = Rect::from_min_size(pos2(window.left(), ui.cursor().top() - PAGE_TOP), vec2(window.width(), STAGE));
    let (page, _) = ui.allocate_exact_size(vec2(ui.available_width(), STAGE - PAGE_TOP), Sense::hover());
    let shown = arrive(ui, ("weapon", &star.name), 0.5);
    let sway = stage::sway(ui);

    // Lit by whoever used it most.
    let mut hands: Vec<(&str, u32)> = Vec::new();
    for duel in combat.duels.iter().filter(|d| d.weapon == star.name && (d.won || star.kills == 0)) {
        match hands.iter_mut().find(|(agent, _)| *agent == duel.agent) {
            Some((_, count)) => *count += 1,
            None => hands.push((&duel.agent, 1)),
        }
    }
    let agent = hands.iter().max_by_key(|(_, count)| *count).map_or("", |(agent, _)| agent);
    let light = art::agent_light(ui, agent);
    stage::set_light(ui, light);
    let mut wall = ui.new_child(UiBuilder::new().max_rect(area));
    wall.set_clip_rect(area.intersect(ui.clip_rect()));
    let middle = pos2(lerp(area.x_range(), 0.7), area.top() + 268.0);
    stage::glow(&wall, middle + sway * -10.0, vec2(area.width() * 0.5, 330.0), light, 0.6 * shown);
    stage::motes(&wall, area.with_min_x(area.center().x), light);
    let word = star.name.to_uppercase();
    let at = pos2(page.left() - 4.0, area.top() + 214.0) + sway * -8.0 - vec2((1.0 - shown) * 40.0, 0.0);
    paint_fitted(ui, at, Align2::LEFT_CENTER, &word, 230.0, page.width() * 0.62, light.gamma_multiply(shown));
    let size = vec2((page.width() * 0.56).min(700.0), 240.0);
    let place = Rect::from_center_size(middle + sway * 12.0 + vec2((1.0 - shown) * 60.0, 58.0), size);
    if !art::weapon(&wall, place, &star.name, shown) {
        // Abilities only have the picture the kill feed uses.
        art::kill_icon(&wall, Rect::from_center_size(place.center(), vec2(280.0, 130.0)), agent, &star.name);
    }

    let row = Rect::from_min_size(page.min, vec2(page.width(), 40.0));
    let bar = &mut ui.new_child(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)));
    period_picker(bar, view.period, actions);

    let figures = [
        (star.kills.to_string(), "Kills"),
        (star.deaths.to_string(), "Deaths to it"),
        (star.openings.to_string(), "Opening kills"),
        (metres(star), "Usual distance"),
        (format::ratio(f64::from(star.kills) / f64::from(star.games.max(1))), "Kills a match"),
    ];
    let base = page.bottom() - LINE_UP - 92.0;
    for (index, (value, label)) in figures.into_iter().enumerate() {
        let x = page.left() + 130.0 * index as f32;
        let value = paint_display(ui, pos2(x, base), Align2::LEFT_TOP, &value, 32.0, TEXT);
        ui.painter().text(value.left_bottom() + vec2(0.0, 3.0), Align2::LEFT_TOP, label, theme::body(14.0), SOFT);
    }
    let words = Rect::from_min_max(pos2(page.left(), row.bottom() + 8.0), pos2(page.center().x, base + 50.0));
    let spoken = format!("{} on stage: {} kills, {} deaths to it", star.name, star.kills, star.deaths);
    ui.interact(words, ui.scope_id().with("star"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
    if let Some((game, kills)) = star.best.as_ref().filter(|(_, kills)| *kills > 1) {
        let spot = Rect::from_min_size(pos2(page.left() + 660.0, base + 4.0), vec2(240.0, 40.0));
        let link = &mut ui.new_child(UiBuilder::new().max_rect(spot).layout(Layout::left_to_right(Align::Center)));
        if quiet(link, &format!("Open your best match, {kills} kills")).clicked() {
            actions.push(Action::Go(Page::Match(game.clone())));
        }
    }

    let line = Rect::from_min_max(pos2(page.left(), page.bottom() - LINE_UP), page.max);
    let line = &mut ui.new_child(UiBuilder::new().max_rect(line));
    ScrollArea::horizontal().id_salt("arms").show(line, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for weapon in all {
                if tile(ui, weapon, agent, weapon.name == star.name) {
                    actions.push(Action::PickWeapon(weapon.name.clone()));
                }
            }
        });
    });
}

fn tile(ui: &mut Ui, weapon: &WeaponStats, agent: &str, on: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(172.0, 138.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, format!("Show {}", weapon.name)));
    if ui.is_rect_visible(rect) {
        let hot = response.hovered() || response.has_focus();
        let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot || on);
        let light = stage::light(ui);
        ui.painter().rect_filled(rect, theme::CARD, BG.lerp_to_gamma(light, 0.1 + 0.12 * near));
        let picture = Rect::from_center_size(rect.center_top() + vec2(0.0, 48.0), vec2(136.0 + 12.0 * near, 58.0));
        if !art::weapon(ui, picture, &weapon.name, 0.8 + 0.2 * near) {
            art::kill_icon(ui, picture.shrink2(vec2(20.0, 8.0)), agent, &weapon.name);
        }
        let corner = rect.left_bottom() + vec2(14.0, -12.0);
        let words = if weapon.kills == 1 { "1 kill".into() } else { format!("{} kills", weapon.kills) };
        let words = ui.painter().text(corner, Align2::LEFT_BOTTOM, words, theme::body(13.0), SOFT);
        let above = words.left_top() - vec2(0.0, 1.0);
        ui.painter().text(above, Align2::LEFT_BOTTOM, &weapon.name, theme::semibold(16.0), TEXT);
        if on {
            ui.painter().rect_stroke(rect, theme::CARD, Stroke::new(2.0, TEXT), StrokeKind::Inside);
        } else {
            ui.painter().rect_stroke(
                rect,
                theme::CARD,
                Stroke::new(1.0, Color32::from_white_alpha(20)),
                StrokeKind::Inside,
            );
        }
    }
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn side_by_side(ui: &mut Ui, all: &[WeaponStats], combat: &Combat) {
    let columns = [
        left("Weapon", 2.0),
        left("Kind", 1.3),
        right("Kills", 0.8),
        right("Share of kills", 1.2),
        right("Deaths to it", 1.1),
        right("Opening kills", 1.2),
        right("Usual distance", 1.3),
        right("Best match", 1.1),
    ];
    let total = all.iter().map(|w| w.kills).sum::<u32>().max(1);
    let rows: Vec<_> = all
        .iter()
        .map(|weapon| {
            let best = weapon.best.as_ref().map_or(0, |(_, kills)| *kills);
            vec![
                Cell::Name(weapon.name.clone()),
                Cell::Muted(art::weapon_class(ui, &weapon.name).unwrap_or_else(|| "Other".into())),
                Cell::Number(weapon.kills.to_string()),
                Cell::Number(format::percent(f64::from(weapon.kills) * 100.0 / f64::from(total))),
                Cell::Number(weapon.deaths.to_string()),
                Cell::Number(weapon.openings.to_string()),
                Cell::Number(metres(weapon)),
                Cell::Number(best.to_string()),
            ]
        })
        .collect();
    table::show(ui, "Weapons", &columns, None, &rows);
    ui.add_space(4.0);
    muted(ui, "Distance is the middle one of all your kills with that weapon.");
    covered(ui, combat);
}
