//! The player's own card, to tilt, turn over and share.

use aventas_core::model::RankRef;
use aventas_core::rank;
use eframe::egui::{CursorIcon, Key, Rect, Role, Sense, Ui, UiBuilder, WidgetInfo, pos2, vec2};

use crate::foil::{self, Finish, Hold, next_finish};
use crate::share::{Face, Subject};
use crate::stage;
use crate::state::{Action, Data, Page, View};
use crate::theme::{self, SOFT, TEXT};
use crate::widgets::{
    PAGE_TOP, Scene, display, focus_ring, message, muted, primary, quiet, remote, secondary, set, text,
};

pub fn card(ui: &mut Ui, data: &Data, view: &View, actions: &mut Vec<Action>) {
    remote(ui, &data.dashboard, actions, |ui, dashboard, actions| {
        let Some(face) = Face::of(dashboard) else {
            set(ui, Scene::default());
            message(ui, "No card yet", "Play a match and your card will be made from it.", |ui| {
                if quiet(ui, "Back to Overview").clicked() {
                    actions.push(Action::Go(Page::Overview));
                }
            });
            return;
        };
        let finish = Finish::of(&face.rank);
        let window = ui.clip_rect();
        let page = ui.max_rect();
        let words = 340.0;
        let stand = Rect::from_min_max(
            pos2(page.left(), window.top() + PAGE_TOP),
            pos2(page.right() - words - 48.0, window.bottom() - 44.0),
        );
        let place = foil::fit(stand);
        stage::glow(ui, place.center(), vec2(place.width() * 1.7, window.height() * 0.8), finish.color, 0.3);
        stage::motes(ui, stand.expand(30.0), finish.color);
        // Everything fits the window, so there is nothing to scroll.
        ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
        held_card(ui, data, view, place, finish, actions);

        let beside = Rect::from_min_size(
            pos2(place.right().max(stand.center().x) + 64.0, (window.center().y - 150.0).max(window.top() + PAGE_TOP)),
            vec2(words.min(page.right() - place.right() - 64.0), 320.0),
        );
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(beside));
        ui.label(display("Your card", 48.0));
        ui.add_space(4.0);
        ui.label(text(
            "Move the mouse to tilt it. Click it to turn it over. The finish follows your rank.",
            theme::body(16.0),
            SOFT,
        ));
        ui.add_space(18.0);
        ui.label(text(format!("{} finish", finish.name), theme::semibold(16.0), TEXT));
        muted(
            ui,
            match next_finish(&face.rank) {
                Some((name, left)) => format!("{left} RR to the {name} finish."),
                None if rank::ladder(&face.rank).is_some() => "The top of the ladder.".into(),
                None => "Finish your placement matches for a ranked finish.".into(),
            },
        );
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            if primary(ui, "Share this side").clicked() {
                actions.push(Action::Share(Subject::Player(Box::new(Face { back: view.card_over, ..face }))));
            }
            if secondary(ui, "Turn it over").clicked() {
                actions.push(Action::TurnCard);
            }
        });
        ui.add_space(6.0);
        if quiet(ui, "Play your story").clicked() {
            actions.push(Action::Go(Page::Story));
        }
    });
}

/// The card at rest in `place`, a way into its own page. Says whether it was
/// picked, or nothing when it isn't drawn yet.
pub(super) fn resting(ui: &mut Ui, data: &Data, rank: &RankRef, place: Rect) -> Option<bool> {
    data.card.front.as_ref()?;
    let response = ui.interact(place, ui.scope_id().with("card"), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Your card"));
    let near = ui.ctx().animate_bool_responsive(response.id, response.hovered() || response.has_focus());
    let held = foil::held(ui, place);
    let hold = Hold { turn: held.turn - 0.28 * (1.0 - near), roll: 0.12 * (1.0 - near), ..held };
    foil::draw(ui, place.scale_from_center(1.0 + 0.06 * near), &data.card, Finish::of(rank), hold);
    Some(response.on_hover_cursor(CursorIcon::PointingHand).clicked())
}

/// The card in `place`, or what is keeping it.
pub(super) fn held_card(ui: &mut Ui, data: &Data, view: &View, place: Rect, finish: Finish, actions: &mut Vec<Action>) {
    let faces = &data.card;
    if faces.front.is_none() || faces.back.is_none() {
        let words = if faces.failed {
            "The card couldn't be drawn. Restart Companion to try again."
        } else {
            "Making your card\u{2026}"
        };
        let ui =
            &mut ui.new_child(UiBuilder::new().max_rect(Rect::from_center_size(place.center(), vec2(260.0, 40.0))));
        ui.vertical_centered(|ui| muted(ui, words));
        return;
    }
    let held = foil::held(ui, place);
    let turned = foil::turning(ui, view.card_over);
    foil::draw(ui, place, faces, finish, Hold { turn: held.turn + turned, ..held });
    let response = ui.interact(place, ui.scope_id().with("card"), Sense::click());
    let side = if view.card_over { "back" } else { "front" };
    let words = format!("Your card, {} finish, showing its {side}", finish.name);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &words));
    focus_ring(ui, &response);
    if response.clicked() || (response.has_focus() && ui.input(|i| i.key_pressed(Key::Space))) {
        actions.push(Action::TurnCard);
    }
    response.on_hover_cursor(CursorIcon::PointingHand);
}
