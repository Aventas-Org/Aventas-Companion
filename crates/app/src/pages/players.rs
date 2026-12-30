use aventas_core::model::PublicSummary;
use aventas_core::rank;
use eframe::egui::{
    Align2, Color32, CursorIcon, Frame, Key, Rect, Role, Sense, Stroke, TextEdit, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::breakdown::{Kind, posters};
use super::teammates::switcher;
use crate::foil::Finish;
use crate::state::{Action, Data, Page, View};
use crate::theme::{self, MUTED, SOFT, TEXT};
use crate::widgets::{
    Hero, Scene, display, focus_ring, form_strip, hero, lane, message, muted, paint_fitted, primary, quiet, remote,
    secondary, section, set, text, title,
};
use crate::{art, stage};

/// The API's own limits for a search term.
const TERM: std::ops::RangeInclusive<usize> = 2..=32;

pub fn players(ui: &mut Ui, data: &Data, view: &mut View, actions: &mut Vec<Action>) {
    // Sova, the scout.
    set(ui, Scene { map: None, agent: Some("Sova") });
    lane(ui, |ui| {
        switcher(ui, false, actions);
        ui.add_space((ui.clip_rect().height() * if data.search.untouched() { 0.14 } else { 0.02 }).max(4.0));
        ui.label(display("Who do you want to look up?", (ui.available_width() * 0.105).min(84.0)));
        ui.add_space(12.0);
        search(ui, view, actions);
        ui.add_space(8.0);
        if data.search.untouched() {
            let sample = data.profile.data.as_ref().is_some_and(|p| p.meta.is_demo);
            let words = if sample {
                "Search for Ember to see a sample player."
            } else {
                "Finds Aventas members who made their profile public."
            };
            ui.label(text(words, theme::body(16.0), SOFT));
            return;
        }
        remote(ui, &data.search, actions, |ui, found, actions| {
            if found.players.is_empty() {
                ui.add_space(20.0);
                ui.label(display("No public profile found", 34.0));
                ui.label(text(
                    "Check the spelling. Members only appear here if they made their profile public.",
                    theme::body(16.0),
                    SOFT,
                ));
                return;
            }
            ui.spacing_mut().item_spacing.y = 0.0;
            for person in &found.players {
                if result(ui, person) {
                    actions.push(Action::Go(Page::Player(person.handle.clone())));
                }
            }
        });
    });
}

/// One long line to write on, in letters as large as the answer deserves.
fn search(ui: &mut Ui, view: &mut View, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 110.0).min(520.0);
        let field = ui.add(
            TextEdit::singleline(&mut view.search)
                .font(theme::semibold(24.0))
                .hint_text(text("Riot ID, such as Nova#AVNT", theme::body(22.0), MUTED))
                .char_limit(*TERM.end())
                .desired_width(width)
                .background_color(Color32::TRANSPARENT)
                .frame(Frame::NONE)
                .margin(vec2(2.0, 12.0)),
        );
        let line = Stroke::new(2.0, if field.has_focus() { stage::light(ui) } else { SOFT });
        ui.painter().hline(field.rect.x_range(), field.rect.bottom(), line);
        ui.add_space(8.0);
        let ready = TERM.contains(&view.search.split('#').next().unwrap_or_default().trim().chars().count());
        let submit = ui.add_enabled_ui(ready, |ui| primary(ui, "Search")).inner.clicked();
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if ready && (submit || entered) {
            actions.push(Action::Search);
        }
    });
}

fn result(ui: &mut Ui, person: &PublicSummary) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 92.0), Sense::click());
    let rank = rank::label(&person.current_rank);
    let detail = format!("{} region, level {}", person.region, person.account_level);
    response.widget_info(|| {
        let words = format!("Player {}#{}, {rank}, {detail}", person.riot_id, person.tagline);
        WidgetInfo::labeled(Role::Button, true, words)
    });
    let hot = response.hovered() || response.has_focus();
    let near = ui.ctx().animate_bool_responsive(response.id.with("near"), hot);
    let light = Finish::of(&person.current_rank).color;
    art::wash(ui, rect, light.gamma_multiply(0.25 * near), Color32::TRANSPARENT);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, Color32::from_white_alpha(26)));
    let emblem = Rect::from_center_size(pos2(rect.left() + 38.0 + 8.0 * near, rect.center().y), Vec2::splat(60.0));
    art::rank_emblem(ui, emblem, &person.current_rank);
    let left = emblem.right() + 18.0;
    let at = pos2(left, rect.center().y + 4.0);
    let name = paint_fitted(ui, at, Align2::LEFT_BOTTOM, &person.riot_id, 32.0, rect.width() * 0.45, TEXT);
    let painter = ui.painter();
    let tag = format!("#{}", person.tagline);
    painter.text(name.right_bottom() + vec2(6.0, -4.0), Align2::LEFT_BOTTOM, tag, theme::body(16.0), SOFT);
    painter.text(at + vec2(0.0, 2.0), Align2::LEFT_TOP, detail, theme::body(14.0), SOFT);
    let right = pos2(rect.right() - 14.0, rect.center().y);
    painter.text(right, Align2::RIGHT_BOTTOM, rank, theme::semibold(16.0), TEXT);
    let peak = format!("Peak {}", rank::label(&person.peak_rank));
    painter.text(right + vec2(0.0, 3.0), Align2::RIGHT_TOP, peak, theme::body(13.0), SOFT);
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn player(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    let back = |ui: &mut Ui, actions: &mut Vec<Action>| {
        if quiet(ui, "Back to search").clicked() {
            actions.push(Action::Go(Page::Players));
        }
    };
    // The hero has its own place for the link.
    if data.player.data.as_ref().is_none_or(|p| p.player.statistics.is_none()) {
        back(ui, actions);
        ui.add_space(8.0);
    }
    remote(ui, &data.player, actions, |ui, found, actions| {
        let profile = &found.player;
        let who = &profile.summary;
        let Some(statistics) = &profile.statistics else {
            title(ui, format!("{}#{}", who.riot_id, who.tagline));
            message(
                ui,
                "No matches yet",
                "This player's profile is public, but no matches have been recorded.",
                |_| {},
            );
            return;
        };
        let opening = Hero {
            name: &who.riot_id,
            tag: Some(&who.tagline),
            rank: &who.current_rank,
            peak: &who.peak_rank,
            pro: None,
            scene: Scene {
                map: profile.top_maps.first().map(|m| m.name.as_str()),
                agent: profile.top_agents.first().map(|a| a.name.as_str()),
            },
            lately: None,
            statistics,
            changes: false,
        };
        let controls = |ui: &mut Ui| {
            if secondary(ui, "Compare with me").clicked() {
                actions.push(Action::Go(Page::Compare(who.handle.clone())));
            }
            ui.add_space(8.0);
            form_strip(ui, &profile.recent_form);
            ui.add_space(8.0);
            back(ui, actions);
        };
        hero(ui, &opening, controls, None::<fn(&mut Ui, Rect)>);
        muted(
            ui,
            format!(
                "{} region, level {}. Averages cover {} ranked matches.",
                who.region, who.account_level, statistics.games
            ),
        );
        section(ui, "Top agents");
        posters(ui, Kind::Agent, &profile.top_agents, false);
        section(ui, "Top maps");
        posters(ui, Kind::Map, &profile.top_maps, false);
    });
}
