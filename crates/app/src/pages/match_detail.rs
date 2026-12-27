use aventas_core::model::{Match, MatchDetail, Statistics};
use aventas_core::rank;
use eframe::egui::{
    Align2, Color32, CornerRadius, Rect, Role, ScrollArea, Sense, Stroke, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use super::review::match_review;
use crate::art;
use crate::format;
use crate::share::Subject;
use crate::state::{Action, Data, Page};
use crate::theme::{self, BG, FIELD, LINE, LOSS, MUTED, SOFT, TEXT, WIN};
use crate::widgets::{arrive, display, muted, remote, result_color, rr, secondary, section, text};

const BANNER: f32 = 300.0;
const PAD: f32 = 24.0;

/// One match, in `pane` at the right of the list it was opened from. Returns how
/// far it has scrolled.
pub fn match_detail(ui: &mut Ui, pane: Rect, data: &Data, page: &Page, actions: &mut Vec<Action>) -> f32 {
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(pane).id_salt("match"));
    ui.set_clip_rect(pane);
    ui.painter().rect_filled(pane, 0, FIELD);
    ui.multiply_opacity(arrive(ui, page, 0.16));
    let scrolled = ScrollArea::vertical().id_salt(format!("{page:?}")).auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        if let Some(detail) = &data.detail.data {
            banner(ui, detail);
        } else {
            ui.add_space(72.0);
        }
        let mut words = ui.available_rect_before_wrap();
        words = Rect::from_min_max(words.min + vec2(PAD, 0.0), words.max - vec2(PAD, 0.0));
        ui.scope_builder(UiBuilder::new().max_rect(words), |ui| {
            remote(ui, &data.detail, actions, |ui, detail, actions| {
                rounds(ui, &detail.game);
                figures(ui, &detail.game);
                ui.add_space(8.0);
                if secondary(ui, "Share this match").clicked() {
                    let mut game = detail.game.clone();
                    game.rr_change = detail.rr_change.or(game.rr_change);
                    actions.push(Action::Share(Subject::Match(Box::new(game))));
                }
                match_review(ui, data, &detail.game, actions);
                let averages = data.dashboard.data.as_ref().map(|d| &d.statistics).filter(|s| s.games > 0);
                if let Some(averages) = averages {
                    comparison(ui, &detail.game, averages);
                }
                if detail.game.competitive() {
                    rank_change(ui, detail);
                }
                section(ui, "Rounds and scoreboard");
                muted(ui, "Round-by-round results and the full lobby need Riot match data, which isn't connected yet.");
            });
        });
        ui.add_space(PAD);
    });
    ui.painter().vline(pane.left() + 0.5, pane.y_range(), Stroke::new(1.0, LINE));
    scrolled.state.clamped_offset().y
}

/// The result over the map it was played on, with the agent played.
fn banner(ui: &mut Ui, detail: &MatchDetail) {
    let game = &detail.game;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), BANNER), Sense::hover());
    art::map_splash(ui, rect, &game.map, CornerRadius::ZERO);
    ui.painter().rect_filled(rect, 0, BG.gamma_multiply(0.3));
    let figure = Rect::from_min_max(pos2(rect.center().x - 40.0, rect.top() + 30.0), rect.right_bottom());
    art::agent_portrait(ui, figure, &game.agent, 1.7, CornerRadius::ZERO);
    art::wash(ui, rect.with_max_x(rect.center().x + 60.0), FIELD.gamma_multiply(0.85), Color32::TRANSPARENT);
    art::wash_down(ui, rect.with_min_y(rect.top() + 120.0), Color32::TRANSPARENT, FIELD);

    let words = Rect::from_min_max(pos2(rect.left() + PAD, rect.top() + 118.0), rect.max - vec2(PAD, 0.0));
    let child = &mut ui.new_child(UiBuilder::new().max_rect(words));
    child.spacing_mut().item_spacing.y = 4.0;
    child.label(display(format::result(game.result), 24.0));
    child.label(display(format::score(game), 56.0).color(result_color(game.result)));
    child.label(text(format!("{} on {}", game.agent, game.map), theme::semibold(16.0), TEXT));
    let when = format!("{}, {}", format::title_case(&game.mode), format::full_date(game.played_at));
    child.label(text(when, theme::body(13.0), SOFT));
    let spoken = format!("{} {} on {}", format::result(game.result), format::score(game), game.map);
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &spoken));
}

fn rounds(ui: &mut Ui, game: &Match) {
    let total = (game.rounds_won + game.rounds_lost).max(1) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    let split = rect.left() + rect.width() * game.rounds_won as f32 / total;
    let painter = ui.painter();
    painter.rect_filled(Rect::from_min_max(rect.min, pos2(split - 1.0, rect.bottom())), CornerRadius::same(3), WIN);
    painter.rect_filled(Rect::from_min_max(pos2(split + 1.0, rect.top()), rect.max), CornerRadius::same(3), LOSS);
    muted(ui, format!("{} rounds won, {} lost", game.rounds_won, game.rounds_lost));
}

fn figures(ui: &mut Ui, game: &Match) {
    ui.add_space(14.0);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
    let shown = [("Kills", game.kills), ("Deaths", game.deaths), ("Assists", game.assists)];
    for (index, (label, value)) in shown.into_iter().enumerate() {
        let left = area.left() + area.width() / 3.0 * index as f32;
        ui.painter().text(pos2(left, area.top()), Align2::LEFT_TOP, value, theme::semibold(28.0), TEXT);
        ui.painter().text(pos2(left, area.bottom()), Align2::LEFT_BOTTOM, label, theme::body(13.0), MUTED);
    }
    let spoken = format!("{} kills, {} deaths, {} assists", game.kills, game.deaths, game.assists);
    ui.interact(area, ui.scope_id().with("kda"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
}

type Metric = (&'static str, f64, f64, fn(f64) -> String, usize, &'static str);

/// A bar for this match, with a mark where the player's average falls.
fn comparison(ui: &mut Ui, game: &Match, average: &Statistics) {
    section(ui, "Against your average");
    let metrics: [Metric; 4] = [
        ("K/D", game.kd(), average.kd, format::ratio, 2, ""),
        ("Combat score", game.acs, average.acs, format::int, 0, ""),
        ("Damage per round", game.adr, average.adr, format::int, 0, ""),
        ("Headshots", game.headshot_percent, average.headshot_percent, format::percent, 0, " pts"),
    ];
    let grown = arrive(ui, ("comparison", &game.id), 0.45);
    for (name, this, usual, show, decimals, unit) in metrics {
        let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        let painter = ui.painter();
        let change = format::signed(this - usual, decimals, unit);
        let color = match &change {
            None => MUTED,
            Some(_) if this > usual => WIN,
            Some(_) => LOSS,
        };
        let change = change.unwrap_or_else(|| "Same".into());
        painter.text(row.left_top(), Align2::LEFT_TOP, name, theme::body(14.0), SOFT);
        painter.text(row.right_top(), Align2::RIGHT_TOP, &change, theme::number(14.0), color);
        painter.text(row.right_top() - vec2(76.0, 0.0), Align2::RIGHT_TOP, show(this), theme::semibold(14.0), TEXT);

        // Both start at zero, and the average always falls inside the track.
        let track = Rect::from_min_size(row.min + vec2(0.0, 25.0), vec2(row.width(), 6.0));
        let full = this.max(usual * 1.5).max(f64::EPSILON);
        let along = |value: f64| track.left() + track.width() * (value / full) as f32;
        painter.rect_filled(track, 3, LINE);
        painter.rect_filled(track.with_max_x(track.left() + (along(this) - track.left()) * grown), 3, color);
        let mark = Rect::from_center_size(pos2(along(usual), track.center().y), vec2(3.0, 16.0));
        painter.rect_filled(mark.expand(1.5), 2, FIELD);
        painter.rect_filled(mark, 1, TEXT);
        let words = format!("{name}: {}, your average is {}", show(this), show(usual));
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
        response.on_hover_text(words);
    }
    let note = format!("The white mark is your average over {} ranked matches.", average.games);
    ui.label(text(note, theme::body(13.0), MUTED));
}

fn rank_change(ui: &mut Ui, detail: &MatchDetail) {
    section(ui, "Rank");
    let at = &detail.rank_at_match;
    let (change, color) = rr(&Match { rr_change: detail.rr_change.or(detail.game.rr_change), ..detail.game.clone() });
    ui.horizontal(|ui| {
        let (emblem, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        art::rank_emblem(ui, emblem, at);
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(4.0);
            ui.label(display(change, 24.0).color(color));
            muted(ui, format!("at {}, {} RR", rank::label(at), at.rr));
        });
    });
}
