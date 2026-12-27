//! The window's own frame: pages down the left, window buttons floating at the
//! top right in place of the Windows title bar, and edges that resize.

use eframe::egui::{
    self, Align, Align2, Area, Color32, CursorIcon, Id, Layout, Order, Painter, PointerButton, Pos2, Rect,
    ResizeDirection, Role, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, Vec2, ViewportCommand, WidgetInfo,
    pos2, vec2,
};

use crate::state::{Action, Page};
use crate::theme::{self, BG, FIELD, HOVER, LOSS, SOFT, TEXT, WIN};
use crate::widgets::{focus_ring, secondary, text};

/// Width of the page list.
pub const RAIL: f32 = 84.0;
const STRIP: f32 = 56.0;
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

/// A layer above the page that stays put while the page scrolls.
fn layer(ui: &Ui, name: &str, rect: Rect, add: impl FnOnce(&mut Ui, Rect)) {
    Area::new(Id::unique(name))
        .order(Order::Middle)
        .fixed_pos(rect.min)
        .movable(false)
        .constrain(false)
        .fade_in(false)
        .show(ui.ctx(), |ui| {
            // Takes the pointer, so nothing underneath reacts to it.
            let (rect, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
            add(ui, rect);
        });
}

/// Every page, one click away. The page's picture shows through.
pub fn rail(ui: &Ui, logo: &TextureHandle, current: &Page, playing: bool, actions: &mut Vec<Action>) {
    let window = ui.ctx().content_rect();
    layer(ui, "rail", window.with_max_x(window.left() + RAIL), |ui, rail| {
        ui.painter().rect_filled(rail, 0, BG.gamma_multiply(0.72));
        ui.painter().vline(rail.right() - 0.5, rail.y_range(), Stroke::new(1.0, Color32::from_white_alpha(20)));
        let mark = Rect::from_center_size(pos2(rail.center().x, rail.top() + 34.0), vec2(30.0, 20.0));
        egui::Image::new(logo).paint_at(ui, mark);
        let size = vec2(68.0, 53.0);
        let mut y = rail.top() + 64.0;
        for (page, label) in Page::NAV {
            // Settings waits at the bottom, apart from the player's own pages.
            if page == Page::Settings {
                y = rail.bottom() - size.y - 8.0;
            }
            let rect = Rect::from_min_size(pos2(rail.center().x - size.x / 2.0, y), size);
            y += size.y + 4.0;
            if entry(ui, rect, &page, label, page == *current, playing && page == Page::Live) {
                actions.push(Action::Go(page));
            }
        }
    });
}

fn entry(ui: &Ui, rect: Rect, page: &Page, label: &str, on: bool, mark: bool) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(label), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, label));
    let color = if on {
        ui.painter().rect_filled(rect, 12, theme::accent(ui.ctx()));
        BG
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 12, Color32::from_white_alpha(18));
        TEXT
    } else {
        SOFT
    };
    let icon = Rect::from_center_size(pos2(rect.center().x, rect.top() + 19.0), Vec2::splat(20.0));
    draw_icon(ui.painter(), icon.min, page, Stroke::new(1.6, color));
    if mark {
        ui.painter().circle(icon.right_top() + vec2(3.0, 0.0), 4.0, WIN, Stroke::new(2.0, BG));
    }
    let words = pos2(rect.center().x, rect.bottom() - 12.0);
    ui.painter().text(words, Align2::CENTER_CENTER, label, theme::medium(11.5), color);
    focus_ring(ui, &response);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Line drawings on a 20 by 20 grid.
fn draw_icon(painter: &Painter, origin: Pos2, page: &Page, line: Stroke) {
    let at = |x: f32, y: f32| origin + vec2(x, y);
    let path = |points: &[(f32, f32)]| _ = painter.line(points.iter().map(|p| at(p.0, p.1)).collect(), line);
    let ring = |x, y, r| _ = painter.circle_stroke(at(x, y), r, line);
    match page {
        Page::Overview => path(&[(3.0, 9.0), (10.0, 3.0), (17.0, 9.0), (17.0, 17.0), (3.0, 17.0), (3.0, 9.0)]),
        Page::Live => {
            ring(10.0, 10.0, 7.0);
            ring(10.0, 10.0, 2.8);
        }
        Page::Matches => [4.0, 10.0, 16.0].iter().for_each(|y| path(&[(3.0, *y), (17.0, *y)])),
        Page::Agents => {
            ring(10.0, 6.5, 3.6);
            let shoulders: Vec<_> = (0..=16)
                .map(|step| {
                    let turn = std::f32::consts::PI * step as f32 / 16.0;
                    (10.0 - 7.0 * turn.cos(), 17.5 - 5.0 * turn.sin())
                })
                .collect();
            path(&shoulders);
        }
        Page::Maps => {
            path(&[(3.0, 5.0), (8.0, 3.0), (12.0, 5.0), (17.0, 3.0), (17.0, 15.0), (12.0, 17.0), (8.0, 15.0)]);
            path(&[(8.0, 15.0), (3.0, 17.0), (3.0, 5.0)]);
            path(&[(8.0, 3.0), (8.0, 15.0)]);
            path(&[(12.0, 5.0), (12.0, 17.0)]);
        }
        Page::Progress => path(&[(3.0, 16.0), (8.0, 10.0), (11.0, 13.0), (17.0, 4.0)]),
        // A medal on its ribbon.
        Page::Grind => {
            ring(10.0, 13.0, 4.6);
            path(&[(7.4, 9.0), (4.5, 2.5), (15.5, 2.5), (12.6, 9.0)]);
        }
        Page::Goals => path(&[(5.0, 18.0), (5.0, 3.0), (16.0, 3.0), (13.0, 7.0), (16.0, 11.0), (5.0, 11.0)]),
        Page::Players => {
            ring(9.0, 9.0, 5.8);
            path(&[(13.2, 13.2), (17.5, 17.5)]);
        }
        _ => {
            for (y, knob) in [(6.0, 13.0), (14.0, 7.0)] {
                path(&[(3.0, y), (knob - 2.4, y)]);
                ring(knob, y, 2.4);
                path(&[(knob + 2.4, y), (17.0, y)]);
            }
        }
    }
}

/// An open match at the right of the window.
pub struct Beside {
    pub width: f32,
    /// How far it has scrolled under the strip, from 0 to 1.
    pub cover: f32,
}

/// The strip across the top of the window: it moves the window and holds
/// `notice`, the window buttons and the way out of an open match, which it
/// returns. `cover` is how far the page under it has scrolled, from 0 to 1.
pub fn strip(
    ui: &Ui,
    left: f32,
    cover: f32,
    beside: Option<Beside>,
    playing: bool,
    notice: impl FnOnce(&mut Ui),
) -> bool {
    let window = ui.ctx().content_rect();
    let area = Rect::from_min_max(pos2(window.left() + left, window.top()), pos2(window.right(), window.top() + STRIP));
    let mut closed = false;
    layer(ui, "strip", area, |ui, bar| {
        let page = bar.with_max_x(bar.right() - beside.as_ref().map_or(0.0, |b| b.width));
        ui.painter().rect_filled(page, 0, BG.gamma_multiply(0.985 * cover));
        if let Some(beside) = &beside {
            ui.painter().rect_filled(bar.with_min_x(page.right()), 0, FIELD.gamma_multiply(0.985 * beside.cover));
        }
        // First, so the controls drawn over it win the pointer.
        let handle = ui.interact(bar, ui.scope_id().with("window-drag"), Sense::click_and_drag());
        if handle.double_clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized(ui)));
        } else if handle.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        let buttons = bar.with_min_x(bar.right() - BUTTON * 3.0);
        let row = Layout::right_to_left(Align::Center);
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(buttons).layout(row));
        ui.spacing_mut().item_spacing.x = 0.0;
        window_buttons(ui);
        if beside.is_some() {
            let corner = Rect::from_min_size(pos2(page.right() + 24.0, bar.top()), vec2(140.0, STRIP));
            let ui = &mut ui.new_child(UiBuilder::new().max_rect(corner).layout(Layout::left_to_right(Align::Center)));
            closed = secondary(ui, "Close match").on_hover_text("Or press Esc").clicked();
        }
        let mut free = Rect::from_min_max(bar.min + vec2(40.0, 0.0), buttons.left_bottom());
        free.max.x = free.max.x.min(page.right() - 16.0);
        let row = Layout::left_to_right(Align::Center);
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(free).layout(row));
        ui.spacing_mut().item_spacing.x = 8.0;
        notice(ui);
        if playing && ui.available_width() > 170.0 {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(12.0);
                ui.label(text("VALORANT is running", theme::body(13.0), SOFT));
            });
        }
    });
    closed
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
        let (rect, response) = ui.allocate_exact_size(vec2(BUTTON, STRIP), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        if response.hovered() {
            ui.painter().rect_filled(rect, 0, if index == 0 { LOSS } else { HOVER });
        }
        let line = Stroke::new(1.2, if response.hovered() { TEXT } else { SOFT });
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
