//! The small window that sums up a session after the game closes, or a week.

use aventas_core::model::MatchResult;
use aventas_core::recap::{Recap, Span};
use eframe::egui::{
    self, CentralPanel, Color32, CornerRadius, Frame, Rect, Stroke, StrokeKind, Ui, UiBuilder, ViewportBuilder,
    ViewportCommand, pos2, vec2,
};

use crate::art::{self, Art};
use crate::theme::{self, BG, EDGE, LOSS, TEXT, WIN};
use crate::widgets::{form_strip, primary, quiet, text};
use crate::{format, platform};

pub const SIZE: [f32; 2] = [420.0, 236.0];
/// Long enough to read, short enough not to be in the way of the next thing.
const STAY: f64 = 25.0;
const MARGIN: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Matches,
    Dismiss,
}

pub fn draw(ui: &mut Ui, recap: &Recap) -> Option<Choice> {
    let mut choice = None;
    let all = ui.max_rect();
    art::map_splash(ui, all, &recap.map, CornerRadius::ZERO);
    ui.painter().rect_filled(all, 0, BG.gamma_multiply(0.45));
    art::wash(ui, all, BG.gamma_multiply(0.95), Color32::TRANSPARENT);
    let figure = Rect::from_min_max(pos2(all.right() - 190.0, all.top() + 8.0), all.max);
    let agent = recap.best.as_ref().filter(|_| recap.span == Span::Week).map_or(&recap.agent, |best| &best.name);
    art::agent_portrait(ui, figure, agent, 1.7, CornerRadius::ZERO);
    ui.painter().rect_stroke(all, 0, Stroke::new(1.0, EDGE), StrokeKind::Inside);

    let inner = &mut ui.new_child(UiBuilder::new().max_rect(all.shrink2(vec2(20.0, 16.0))));
    inner.spacing_mut().item_spacing.y = 6.0;
    let (won, lost) = (recap.count(MatchResult::Victory), recap.count(MatchResult::Defeat));
    let tally = format!("{won} won, {lost} lost");
    let tally = if recap.span == Span::Week { format!("Last week: {tally}") } else { tally };
    inner.label(text(tally, theme::semibold(18.0), TEXT));
    let (headline, color) = match recap.rr {
        Some(rr) => {
            let change = format::signed(f64::from(rr), 0, " RR").unwrap_or_else(|| "0 RR".into());
            (change, if rr < 0 { LOSS } else { WIN })
        }
        None => (format!("{} K/D", format::ratio(recap.kd)), TEXT),
    };
    inner.label(text(headline, theme::semibold(46.0), color));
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

struct Window {
    recap: Recap,
    placed: bool,
    /// Seconds left to show, and when that was last counted down.
    left: f64,
    seen: f64,
}

impl eframe::App for Window {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if !self.placed {
            self.placed = true;
            if let Some([right, bottom]) = platform::corner() {
                let scale = ctx.pixels_per_point();
                let corner = pos2(right / scale - SIZE[0] - MARGIN, bottom / scale - SIZE[1] - MARGIN);
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(corner));
            }
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        }
        // Wait while someone is reading or about to click.
        let (now, hovered) = ctx.input(|i| (i.time, i.pointer.hover_pos().is_some()));
        if !hovered {
            self.left -= (now - self.seen).clamp(0.0, 1.0);
        }
        self.seen = now;
        if self.left <= 0.0 {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let choice = CentralPanel::default().frame(Frame::new().fill(BG)).show(ui, |ui| draw(ui, &self.recap)).inner;
        if choice == Some(Choice::Matches) {
            platform::open_matches();
        }
        if choice.is_some() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

/// Runs the window until it is dismissed. Never takes focus.
pub fn open(recap: Recap) -> eframe::Result {
    let viewport = ViewportBuilder::default()
        .with_title("Aventas Companion recap")
        .with_inner_size(SIZE)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top()
        .with_active(false)
        .with_visible(false);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Aventas Companion recap",
        options,
        Box::new(move |context| {
            theme::install(&context.egui_ctx);
            if let Some(dir) = aventas_core::art::default_dir() {
                Art::install(&context.egui_ctx, dir);
            }
            Ok(Box::new(Window { recap, placed: false, left: STAY, seen: 0.0 }))
        }),
    )
}
