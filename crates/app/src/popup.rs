//! A small window at the bottom right of the screen, in a process of its own.

use std::time::Duration;

use eframe::egui::{self, CentralPanel, Frame, Ui, ViewportBuilder, ViewportCommand, pos2};

use crate::art::Art;
use crate::platform;
use crate::theme::{self, BG};

const MARGIN: f32 = 16.0;

struct Window<F> {
    /// Draws the window. `Some` once the player has answered.
    draw: F,
    size: [f32; 2],
    placed: bool,
    /// Seconds left to show, and when that was last counted down.
    left: f64,
    seen: f64,
}

impl<F: FnMut(&mut Ui) -> Option<()>> eframe::App for Window<F> {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if !self.placed {
            self.placed = true;
            if let Some([right, bottom]) = platform::corner() {
                let scale = ctx.pixels_per_point();
                let corner = pos2(right / scale - self.size[0] - MARGIN, bottom / scale - self.size[1] - MARGIN);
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
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if CentralPanel::default().frame(Frame::new().fill(BG)).show(ui, |ui| (self.draw)(ui)).inner.is_some() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

/// Runs the window until it is answered or has been up for `stay` seconds.
/// Never takes focus.
pub fn open(
    title: &str,
    size: [f32; 2],
    stay: f64,
    draw: impl FnMut(&mut Ui) -> Option<()> + 'static,
) -> eframe::Result {
    let viewport = ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(size)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top()
        .with_active(false)
        .with_visible(false);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        title,
        options,
        Box::new(move |context| {
            theme::install(&context.egui_ctx);
            if let Some(dir) = aventas_core::art::default_dir() {
                Art::install(&context.egui_ctx, dir);
            }
            Ok(Box::new(Window { draw, size, placed: false, left: stay, seen: 0.0 }))
        }),
    )
}
