//! The window's own frame: one bar with the logo, pages and window buttons in
//! place of the Windows title bar, and edges that resize.

use eframe::egui::{
    self, Align, Align2, CursorIcon, Frame, Layout, Margin, Panel, PointerButton, Rect, ResizeDirection, Role, Sense,
    Stroke, StrokeKind, TextureHandle, Ui, ViewportCommand, WidgetInfo, pos2, vec2,
};

use crate::state::{Action, Page};
use crate::theme::{self, GOLD, HOVER, LINE, LOSS, MUTED, PANEL, SIDEBAR, TEXT};
use crate::widgets::{focus_ring, text};

const HEIGHT: f32 = 52.0;
const BUTTON: f32 = 44.0;
const EDGE: f32 = 5.0;

fn maximized(ui: &Ui) -> bool {
    ui.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// Resizing from the window's edges, which Windows leaves to us without its
/// own frame.
pub fn resize_edges(ui: &Ui) {
    let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) else { return };
    if maximized(ui) {
        return;
    }
    let window = ui.ctx().content_rect();
    let (west, east) = (pointer.x < window.left() + EDGE, pointer.x > window.right() - EDGE);
    let (north, south) = (pointer.y < window.top() + EDGE, pointer.y > window.bottom() - EDGE);
    let (direction, cursor) = match (north, south, west, east) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        (true, _, _, true) => (ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (_, true, true, _) => (ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
        (true, ..) => (ResizeDirection::North, CursorIcon::ResizeVertical),
        (_, true, ..) => (ResizeDirection::South, CursorIcon::ResizeVertical),
        (_, _, true, _) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (_, _, _, true) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
        _ => return,
    };
    ui.ctx().set_cursor_icon(cursor);
    if ui.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
        ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}

/// `current` is the open page, or `None` while signed out.
pub fn top_bar(ui: &mut Ui, logo: &TextureHandle, current: Option<&Page>, playing: bool, actions: &mut Vec<Action>) {
    let frame = Frame::new().fill(SIDEBAR).inner_margin(Margin { left: 20, right: 0, top: 0, bottom: 0 });
    Panel::top("bar").exact_size(HEIGHT).show_separator_line(false).frame(frame).show(ui, |ui| {
        let bar = ui.max_rect();
        ui.painter().hline(ui.clip_rect().x_range(), bar.bottom() - 0.5, Stroke::new(1.0, LINE));
        // First, so the controls drawn over it win the pointer.
        let handle = ui.interact(bar, ui.scope_id().with("move"), Sense::click_and_drag());
        if handle.double_clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized(ui)));
        } else if handle.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        ui.horizontal_centered(|ui| {
            ui.add(egui::Image::new(logo).fit_to_exact_size(vec2(27.0, 18.0)));
            ui.label(text("Companion", theme::semibold(15.0), TEXT));
            ui.add_space(12.0);
            if let Some(current) = current {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (page, label) in Page::NAV {
                    if tab(ui, label, page == *current) {
                        actions.push(Action::Go(page));
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                window_buttons(ui);
                if playing {
                    ui.add_space(12.0);
                    if ui.available_width() > 160.0 {
                        ui.label(text("VALORANT is running", theme::body(13.0), MUTED));
                        ui.add_space(8.0);
                    }
                    let (dot, response) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, GOLD);
                    response.on_hover_text("VALORANT is running");
                }
            });
        });
    });
}

fn tab(ui: &mut Ui, label: &str, on: bool) -> bool {
    let words = ui.painter().layout_no_wrap(label.into(), theme::medium(14.0), TEXT);
    let (rect, response) = ui.allocate_exact_size(vec2(words.size().x + 24.0, 34.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, label));
    let color = if on || response.hovered() { TEXT } else { MUTED };
    if on || response.hovered() {
        ui.painter().rect_filled(rect, theme::RADIUS, if on { HOVER } else { PANEL });
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, theme::medium(14.0), color);
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Close, maximise and minimise, from the right.
fn window_buttons(ui: &mut Ui) {
    let full = maximized(ui);
    let buttons = [
        ("Close", ViewportCommand::Close),
        (if full { "Restore" } else { "Maximise" }, ViewportCommand::Maximized(!full)),
        ("Minimise", ViewportCommand::Minimized(true)),
    ];
    for (index, (label, command)) in buttons.into_iter().enumerate() {
        let (rect, response) = ui.allocate_exact_size(vec2(BUTTON, HEIGHT), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        if response.hovered() {
            ui.painter().rect_filled(rect, 0, if index == 0 { LOSS } else { HOVER });
        }
        let line = Stroke::new(1.2, if response.hovered() { TEXT } else { MUTED });
        let (c, r, painter) = (rect.center(), 5.0, ui.painter());
        match index {
            0 => {
                painter.line_segment([c - vec2(r, r), c + vec2(r, r)], line);
                painter.line_segment([c + vec2(-r, r), c + vec2(r, -r)], line);
            }
            1 => {
                if full {
                    painter
                        .line(vec![pos2(c.x - 2.0, c.y - r), pos2(c.x + r, c.y - r), pos2(c.x + r, c.y + 2.0)], line);
                }
                let shift = if full { 3.0 } else { 0.0 };
                let square = Rect::from_min_max(c - vec2(r, r - shift), c + vec2(r - shift, r));
                painter.rect_stroke(square, 1, line, StrokeKind::Middle);
            }
            _ => _ = painter.hline((c.x - r)..=(c.x + r), c.y, line),
        }
        focus_ring(ui, &response);
        if response.clicked() {
            ui.ctx().send_viewport_cmd(command);
        }
    }
}
