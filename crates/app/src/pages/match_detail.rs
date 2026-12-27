use aventas_core::model::{Match, MatchDetail, Statistics};
use aventas_core::rank;
use eframe::egui::{Align, Color32, CornerRadius, Layout, Rect, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use crate::art;
use crate::format;
use crate::state::{Action, Data, Page};
use crate::table::{self, Cell, left, right};
use crate::theme::{self, BG, LOSS, MUTED, TEXT, WIN};
use crate::widgets::{Figure, figures, muted, quiet, remote, section, text};

const BANNER: f32 = 208.0;

pub fn match_detail(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    if quiet(ui, "Back to matches").clicked() {
        actions.push(Action::Go(Page::Matches));
    }
    ui.add_space(4.0);
    remote(ui, &data.detail, actions, |ui, detail, _| {
        let game = &detail.game;
        banner(ui, game);
        rounds(ui, game);
        ui.add_space(12.0);
        figures(
            ui,
            &[
                Figure::new("Kills / deaths / assists", format!("{}/{}/{}", game.kills, game.deaths, game.assists)),
                Figure::new("K/D", format::ratio(game.kd())),
                Figure::new("Combat score", format::int(game.acs)),
                Figure::new("Damage per round", format::int(game.adr)),
                Figure::new("Headshots", format::percent(game.headshot_percent)),
            ],
        );

        let averages = data.dashboard.data.as_ref().map(|d| &d.statistics).filter(|s| s.games > 0);
        let gap = 40.0;
        let width = ui.available_width() - gap;
        let main = width * 0.62;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if let Some(averages) = averages {
                ui.allocate_ui_with_layout(vec2(main, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(main);
                    comparison(ui, game, averages);
                });
                ui.add_space(gap);
            }
            if game.mode == "competitive" {
                ui.allocate_ui_with_layout(vec2(width - main, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(width - main);
                    rank_change(ui, detail);
                });
            }
        });

        section(ui, "Rounds and scoreboard");
        muted(
            ui,
            "Round-by-round results and the full lobby aren't available yet. They need Riot match data, which isn't connected.",
        );
    });
}

/// The result over the map it was played on, with the agent played.
fn banner(ui: &mut Ui, game: &Match) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), BANNER), Sense::hover());
    let corners = CornerRadius::same(8);
    art::map_splash(ui, rect, &game.map, corners);
    // Dark enough under the words for any map; square ends stay inside the
    // rounded corners.
    let shade = Rect::from_min_max(rect.min + vec2(8.0, 0.0), pos2(rect.left() + rect.width() * 0.75, rect.bottom()));
    let edge = Rect::from_min_max(rect.min, pos2(rect.left() + 8.0, rect.bottom()));
    let dark = Color32::from_rgba_unmultiplied(BG.r(), BG.g(), BG.b(), 235);
    ui.painter().rect_filled(edge, CornerRadius { ne: 0, se: 0, ..corners }, dark);
    art::wash(ui, shade, dark, Color32::TRANSPARENT);
    let figure = Rect::from_min_max(pos2(rect.right() - 300.0, rect.top() + 10.0), rect.max - vec2(20.0, 0.0));
    art::agent_portrait(ui, figure, &game.agent, 2.0, CornerRadius::ZERO);

    let ui = &mut ui.new_child(UiBuilder::new().max_rect(rect.shrink2(vec2(28.0, 40.0))));
    ui.spacing_mut().item_spacing.y = 6.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        ui.label(text(format::result(game.result), theme::semibold(44.0), TEXT));
        ui.label(text(format::score(game), theme::number(44.0), TEXT));
    });
    ui.label(text(format!("{} on {}", game.agent, game.map), theme::semibold(18.0), TEXT));
    ui.label(text(
        format!("{}, {}", format::title_case(&game.mode), format::full_date(game.played_at)),
        theme::body(14.0),
        TEXT,
    ));
}

fn rounds(ui: &mut Ui, game: &Match) {
    ui.add_space(4.0);
    let total = (game.rounds_won + game.rounds_lost).max(1) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    let split = rect.left() + rect.width() * game.rounds_won as f32 / total;
    let painter = ui.painter();
    painter.rect_filled(Rect::from_min_max(rect.min, pos2(split - 1.0, rect.bottom())), CornerRadius::same(3), WIN);
    painter.rect_filled(Rect::from_min_max(pos2(split + 1.0, rect.top()), rect.max), CornerRadius::same(3), LOSS);
    muted(ui, format!("{} rounds won, {} lost", game.rounds_won, game.rounds_lost));
}

type Metric = (&'static str, f64, f64, fn(f64) -> String, usize, &'static str);

fn comparison(ui: &mut Ui, game: &Match, average: &Statistics) {
    section(ui, "Against your average");
    let metrics: [Metric; 4] = [
        ("K/D", game.kd(), average.kd, format::ratio, 2, ""),
        ("Combat score", game.acs, average.acs, format::int, 0, ""),
        ("Damage per round", game.adr, average.adr, format::int, 0, ""),
        ("Headshots", game.headshot_percent, average.headshot_percent, format::percent, 0, " pts"),
    ];
    let rows: Vec<_> = metrics
        .iter()
        .map(|(name, this, usual, show, decimals, unit)| {
            vec![
                Cell::Name((*name).into()),
                Cell::Number(show(*this)),
                Cell::Number(show(*usual)),
                match format::signed(this - usual, *decimals, unit) {
                    Some(change) => Cell::Tinted(change, if this > usual { WIN } else { LOSS }),
                    None => Cell::Muted("Same".into()),
                },
            ]
        })
        .collect();
    let columns = [left("", 1.6), right("This match", 1.0), right("Average", 1.0), right("Difference", 1.0)];
    table::show(ui, "average", &columns, None, &rows, false);
    ui.add_space(4.0);
    ui.label(text(format!("Averages cover your {} competitive matches.", average.games), theme::body(13.0), MUTED));
}

fn rank_change(ui: &mut Ui, detail: &MatchDetail) {
    section(ui, "Rank");
    let at = &detail.rank_at_match;
    let change = detail
        .rr_change
        .and_then(|rr| format::signed(f64::from(rr), 0, " RR"))
        .unwrap_or_else(|| "No RR change".into());
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let (emblem, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
        art::rank_emblem(ui, emblem, at);
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add_space(6.0);
            ui.label(text(change, theme::number(24.0), TEXT));
            muted(ui, format!("at {}, {} RR", rank::label(at), at.rr));
        });
    });
}
