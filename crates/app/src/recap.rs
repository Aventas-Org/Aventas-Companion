//! The small window that sums up a session after the game closes, or a week.

use aventas_core::model::MatchResult;
use aventas_core::recap::{Recap, Span};
use eframe::egui::{Color32, CornerRadius, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};

use crate::art;
use crate::theme::{self, BG, EDGE, LOSS, TEXT, WIN};
use crate::widgets::{form_strip, primary, quiet, text};
use crate::{format, platform, popup, stage};

pub const SIZE: [f32; 2] = [480.0, 268.0];
/// Long enough to read, short enough not to be in the way of the next thing.
const STAY: f64 = 25.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Matches,
    Dismiss,
}

pub fn draw(ui: &mut Ui, recap: &Recap) -> Option<Choice> {
    let mut choice = None;
    let all = ui.max_rect();
    art::map_splash(ui, all, &recap.map, CornerRadius::ZERO);
    ui.painter().rect_filled(all, 0, BG.gamma_multiply(0.6));
    art::wash(ui, all, BG.gamma_multiply(0.95), Color32::TRANSPARENT);
    let agent = recap.best.as_ref().filter(|_| recap.span == Span::Week).map_or(&recap.agent, |best| &best.name);
    let light = art::agent_light(ui, agent);
    let middle = all.right() - 112.0;
    stage::glow(ui, pos2(middle, all.top() + 110.0), vec2(230.0, 200.0), light, 0.65);
    art::agent_figure(ui, all, agent, middle, all.top() + 10.0, 480.0, 1.0);
    ui.painter().rect_filled(all.with_min_y(all.bottom() - 3.0), 0, light);
    ui.painter().rect_stroke(all, 0, Stroke::new(1.0, EDGE), StrokeKind::Inside);

    let inner = &mut ui.new_child(UiBuilder::new().max_rect(all.shrink2(vec2(20.0, 16.0))));
    inner.spacing_mut().item_spacing.y = 6.0;
    let (won, lost) = (recap.count(MatchResult::Victory), recap.count(MatchResult::Defeat));
    let tally = format!("{won} won, {lost} lost");
    let tally = if recap.span == Span::Week { format!("Last week: {tally}") } else { tally };
    inner.label(text(tally, theme::semibold(17.0), TEXT));
    let (headline, color) = match recap.rr {
        Some(rr) => {
            let change = format::signed(f64::from(rr), 0, " RR").unwrap_or_else(|| "0 RR".into());
            (change, if rr < 0 { LOSS } else { WIN })
        }
        None => (format!("{} K/D", format::ratio(recap.kd)), TEXT),
    };
    inner.label(text(headline, theme::poster(48.0), color));
    inner.label(text(
        format!("{} K/D, {} combat score", format::ratio(recap.kd), format::int(recap.acs)),
        theme::body(14.0),
        TEXT,
    ));
    match &recap.best {
        Some(best) if recap.span == Span::Week => {
            let words = format!("Best agent {}, {} of {} won", best.name, best.won, best.games);
            inner.label(text(words, theme::medium(15.0), TEXT));
        }
        // A long session keeps its latest matches; the line above has the total.
        _ => form_strip(inner, &recap.results[..recap.results.len().min(7)]),
    }
    inner.add_space(6.0);
    inner.horizontal(|ui| {
        if primary(ui, "See matches").clicked() {
            choice = Some(Choice::Matches);
        }
        if quiet(ui, "Dismiss").clicked() {
            choice = Some(Choice::Dismiss);
        }
    });
    choice
}

/// Shows the recap until it is dismissed.
pub fn open(recap: Recap) -> eframe::Result {
    popup::open("Aventas Companion recap", SIZE, STAY, move |ui| {
        let choice = draw(ui, &recap)?;
        if choice == Choice::Matches {
            platform::tell(platform::MATCHES);
        }
        Some(())
    })
}
