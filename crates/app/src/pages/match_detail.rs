use aventas_core::rank;
use eframe::egui::{CornerRadius, Rect, Sense, Ui, pos2, vec2};

use crate::format;
use crate::state::{Action, Data, Page};
use crate::theme::{self, LOSS, MUTED, TEXT, WIN};
use crate::widgets::{Figure, figures, muted, quiet, remote, section, text};

pub fn match_detail(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    if quiet(ui, "Back to matches").clicked() {
        actions.push(Action::Go(Page::Matches));
    }
    ui.add_space(8.0);
    remote(ui, &data.detail, actions, |ui, detail, _| {
        let game = &detail.game;
        ui.horizontal(|ui| {
            ui.label(text(format::result(game.result), theme::semibold(30.0), TEXT));
            ui.label(text(format::score(game), theme::number(30.0), MUTED));
        });
        ui.label(text(format!("{} on {}", game.agent, game.map), theme::medium(16.0), TEXT));
        muted(ui, format!("{}, {}", format::title_case(&game.mode), format::full_date(game.played_at)));
        ui.add_space(12.0);

        let total = (game.rounds_won + game.rounds_lost).max(1) as f32;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
        let split = rect.left() + rect.width() * game.rounds_won as f32 / total;
        let painter = ui.painter();
        painter.rect_filled(Rect::from_min_max(rect.min, pos2(split - 1.0, rect.bottom())), CornerRadius::same(3), WIN);
        painter.rect_filled(Rect::from_min_max(pos2(split + 1.0, rect.top()), rect.max), CornerRadius::same(3), LOSS);
        muted(ui, format!("{} rounds won, {} lost", game.rounds_won, game.rounds_lost));
        ui.add_space(16.0);

        let versus = detail.comparison.acs_delta_pct;
        figures(
            ui,
            &[
                Figure::new("Kills / deaths / assists", format!("{}/{}/{}", game.kills, game.deaths, game.assists)),
                Figure::new("K/D", format::ratio(game.kd())),
                Figure::new("Combat score", format::int(game.acs)).change(format::signed(versus, 0, "%"), versus > 0.0),
                Figure::new("Damage per round", format::int(game.adr)),
                Figure::new("Headshots", format::percent(game.headshot_percent)),
            ],
        );
        muted(
            ui,
            format!(
                "Your combat score over your last 10 matches averages {}.",
                format::int(detail.comparison.recent_acs)
            ),
        );

        if game.mode == "competitive" {
            section(ui, "Rank");
            let change = detail
                .rr_change
                .and_then(|rr| format::signed(f64::from(rr), 0, " RR"))
                .unwrap_or_else(|| "No RR change".into());
            ui.horizontal(|ui| {
                ui.label(text(change, theme::number(20.0), TEXT));
                muted(ui, format!("at {}, {} RR", rank::label(&detail.rank_at_match), detail.rank_at_match.rr));
            });
        }
        section(ui, "Rounds and scoreboard");
        muted(
            ui,
            "Round-by-round results and the full lobby aren't available yet. They need Riot match data, which isn't connected.",
        );
    });
}
