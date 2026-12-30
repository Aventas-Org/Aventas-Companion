use aventas_core::combat::{Combat, WeaponStats};
use eframe::egui::{Rect, Ui, lerp, pos2, vec2};

use super::breakdown::{Line, headline, line, numbers_switch};
use crate::state::{Action, Data, Page, View};
use crate::table::{self, Cell, left, right};
use crate::theme::SOFT;
use crate::widgets::{Figure, Scene, lane, message, muted, quiet, remote, secondary, set};
use crate::{art, format, stage};

fn metres(weapon: &WeaponStats) -> String {
    weapon.metres.map_or("\u{2013}".into(), |m| format!("{m:.0} m"))
}

pub fn weapons(ui: &mut Ui, data: &Data, view: &View, actions: &mut Vec<Action>) {
    remote(ui, &data.combat, actions, |ui, combat, actions| {
        let all = combat.weapons();
        let Some(star) = all.iter().find(|w| Some(&w.name) == view.weapon.as_ref()).or(all.first()) else {
            set(ui, Scene::default());
            no_rounds(ui, combat, "No weapon stats yet", Page::Weapons, actions);
            return;
        };
        if view.all_numbers {
            side_by_side(ui, &all, combat);
            ui.add_space(12.0);
            numbers_switch(ui, true, actions);
            return;
        }
        scenery(ui, star, hands(combat, star));
        lane(ui, |ui| simple(ui, &all, star, combat, actions));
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

/// Who the player holds a weapon as most, for the light it stands in and for
/// abilities, whose pictures belong to an agent.
fn hands<'a>(combat: &'a Combat, weapon: &WeaponStats) -> &'a str {
    let mut hands: Vec<(&str, u32)> = Vec::new();
    for duel in combat.duels.iter().filter(|d| d.weapon == weapon.name && (d.won || weapon.kills == 0)) {
        match hands.iter_mut().find(|(agent, _)| *agent == duel.agent) {
            Some((_, count)) => *count += 1,
            None => hands.push((&duel.agent, 1)),
        }
    }
    hands.iter().max_by_key(|(_, count)| *count).map_or("", |(agent, _)| agent)
}

fn picture(ui: &Ui, place: Rect, weapon: &str, agent: &str) {
    if !art::weapon(ui, place, weapon, 1.0) {
        // Abilities only have the picture the kill feed uses.
        art::kill_icon(ui, place.shrink2(place.size() * vec2(0.14, 0.1)), agent, weapon);
    }
}

/// The picked weapon at the right of the window, in its light.
fn scenery(ui: &Ui, star: &WeaponStats, agent: &str) {
    let window = ui.clip_rect();
    let light = art::agent_light(ui, agent);
    stage::set_light(ui, light);
    let middle = pos2(lerp(window.x_range(), 0.82), lerp(window.y_range(), 0.42));
    stage::glow(ui, middle, vec2(window.width() * 0.4, window.height() * 0.6), light, 0.5);
    let width = window.width() * 0.3;
    picture(ui, Rect::from_center_size(middle, vec2(width, width * 0.42)), &star.name, agent);
}

fn simple(ui: &mut Ui, all: &[WeaponStats], star: &WeaponStats, combat: &Combat, actions: &mut Vec<Action>) {
    let total = all.iter().map(|w| w.kills).sum::<u32>().max(1);
    let share = |weapon: &WeaponStats| f64::from(weapon.kills) * 100.0 / f64::from(total);
    let sentence = format!("{} of your kills are with {}.", format::percent(share(star)), star.name);
    let items = [
        Figure::new("Kills", star.kills.to_string()),
        Figure::new("Kills a match", format::ratio(f64::from(star.kills) / f64::from(star.games.max(1)))),
        Figure::new("Usual distance", metres(star)),
    ];
    headline(ui, &star.name, &sentence, &items);
    if let Some((game, kills)) = star.best.as_ref().filter(|(_, kills)| *kills > 1)
        && quiet(ui, &format!("Open your best match, {kills} kills")).clicked()
    {
        actions.push(Action::Go(Page::Match(game.clone())));
    }
    ui.add_space(20.0);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for weapon in all {
            let entry = Line {
                name: &weapon.name,
                under: if weapon.kills == 1 { "1 kill".into() } else { format!("{} kills", weapon.kills) },
                share: share(weapon),
                unit: "of kills",
                color: SOFT,
                on: weapon.name == star.name,
            };
            if line(ui, &entry, |ui, place| picture(ui, place, &weapon.name, hands(combat, weapon))) {
                actions.push(Action::PickWeapon(weapon.name.clone()));
            }
        }
    });
    ui.add_space(12.0);
    covered(ui, combat);
    numbers_switch(ui, false, actions);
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
