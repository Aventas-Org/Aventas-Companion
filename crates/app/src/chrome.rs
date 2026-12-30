//! The window's own frame: the pages in large type across the top, window
//! buttons in place of the Windows title bar, and edges that resize.

use eframe::egui::{
    self, Align, Align2, Area, Color32, CursorIcon, Id, Layout, Order, PointerButton, Rect, ResizeDirection, Role,
    Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, Vec2, ViewportCommand, WidgetInfo, pos2, vec2,
};

use crate::stage;
use crate::state::{Action, Page};
use crate::theme::{self, BG, HOVER, LOSS, SOFT, TEXT, WIN};
use crate::widgets::{focus_ring, segmented};

/// The space beside every page.
pub const MARGIN: f32 = 40.0;
pub const FOOTER: f32 = 38.0;
/// The height of the row of tabs at the top of a page.
pub const TABS: f32 = 40.0;
const STRIP: f32 = 68.0;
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

/// The strip across the top of the window: it moves the window and holds the
/// pages and the window buttons. `cover` is how far the page under it has
/// scrolled, from 0 to 1.
pub fn strip(ui: &Ui, cover: f32, content: impl FnOnce(&mut Ui, Rect)) {
    let window = ui.ctx().content_rect();
    layer(ui, "strip", window.with_max_y(window.top() + STRIP), |ui, bar| {
        ui.painter().rect_filled(bar, 0, BG.gamma_multiply(0.97 * cover));
        // First, so the controls drawn over it win the pointer.
        let handle = ui.interact(bar, ui.scope_id().with("window-drag"), Sense::click_and_drag());
        if handle.double_clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized(ui)));
        } else if handle.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        let buttons = bar.with_min_x(bar.right() - BUTTON * 3.0);
        let row = Layout::right_to_left(Align::Center);
        let corner = &mut ui.new_child(UiBuilder::new().max_rect(buttons).layout(row));
        corner.spacing_mut().item_spacing.x = 0.0;
        window_buttons(corner);
        content(ui, bar.with_max_x(buttons.left()));
    });
}

/// Every page by name, as large as the window allows. The open one is lit from
/// below in the colour of whoever the page is about.
pub fn pages(ui: &mut Ui, bar: Rect, logo: &TextureHandle, current: &Page, playing: bool, actions: &mut Vec<Action>) {
    let mark = Rect::from_center_size(pos2(bar.left() + MARGIN + 17.0, bar.center().y), vec2(36.0, 24.0));
    egui::Image::new(logo).paint_at(ui, mark);
    let tools = Rect::from_center_size(pos2(bar.right() - 26.0, bar.center().y), Vec2::splat(40.0));
    let names = &Page::NAV[..Page::NAV.len() - 1];
    let room = tools.left() - 16.0 - (mark.right() + 26.0);
    // Laid out once at a known size, then as large as the room takes.
    let measure = |size: f32| -> Vec<f32> {
        names
            .iter()
            .map(|(_, name)| {
                let galley = ui.painter().layout_no_wrap((*name).to_owned(), theme::poster(size), TEXT);
                galley.size().x + size * 1.5
            })
            .collect()
    };
    let size = (room / measure(20.0).iter().sum::<f32>() * 20.0).min((bar.width() / 70.0).clamp(17.5, 22.0)) - 0.1;
    let mut x = mark.right() + 26.0;
    let mut lit = None;
    for ((page, name), width) in names.iter().zip(measure(size)) {
        let rect = Rect::from_min_max(pos2(x, bar.top()), pos2(x + width, bar.bottom()));
        x = rect.right();
        let on = page == current;
        let response = ui.interact(rect, ui.scope_id().with(name), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, *name));
        let ink = if on || response.hovered() { TEXT } else { SOFT.gamma_multiply(0.72) };
        let word = ui.painter().text(rect.center(), Align2::CENTER_CENTER, name, theme::poster(size), ink);
        if on {
            lit = Some(word);
        }
        if playing && *page == Page::Matches {
            ui.painter().circle_filled(word.right_top() + vec2(4.0, 3.0), 4.0, WIN);
        }
        focus_ring(ui, &response);
        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            actions.push(Action::Go(page.clone()));
        }
    }
    if let Some(word) = lit {
        spotlight(ui, bar, word);
    }
    settings(ui, tools, *current == Page::Settings, actions);
}

/// The pages under the open menu entry, side by side.
pub fn tabs(ui: &mut Ui, tabs: &[(Page, &str)], current: &Page, actions: &mut Vec<Action>) {
    let options: Vec<_> = tabs.iter().enumerate().map(|(index, (_, name))| (index, *name)).collect();
    let on = tabs.iter().position(|(page, _)| page == current).unwrap_or_default();
    if let Some(picked) = segmented(ui, on, &options) {
        actions.push(Action::Go(tabs[picked].0.clone()));
    }
}

/// One light, which slides to the page that was picked.
fn spotlight(ui: &mut Ui, bar: Rect, word: Rect) {
    let glide = |name: &str, goal: f32| match ui.style().animation_time {
        0.0 => goal,
        _ => ui.ctx().animate_value_with_time(Id::unique(name), goal, 0.22),
    };
    let (middle, half) = (glide("lit-middle", word.center().x), glide("lit-half", word.width() / 2.0));
    let light = stage::light(ui);
    let floor = bar.bottom() - 9.0;
    let clipped = &mut ui.new_child(UiBuilder::new().max_rect(bar));
    clipped.set_clip_rect(bar.with_max_y(floor));
    stage::glow(clipped, pos2(middle, floor), vec2(half * 1.7, 38.0), light, 0.42);
    let line = Rect::from_min_max(pos2(middle - half, floor - 1.5), pos2(middle + half, floor + 1.5));
    ui.painter().rect_filled(line, 2, light);
}

fn settings(ui: &Ui, rect: Rect, on: bool, actions: &mut Vec<Action>) {
    let response = ui.interact(rect, ui.scope_id().with("Settings"), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, "Settings"));
    if on || response.hovered() {
        ui.painter().circle_filled(rect.center(), 20.0, Color32::from_white_alpha(if on { 40 } else { 20 }));
    }
    let line = Stroke::new(1.6, if on || response.hovered() { TEXT } else { SOFT });
    let at = |x: f32, y: f32| rect.center() + vec2(x - 10.0, y - 10.0);
    for (y, knob) in [(6.0, 13.0), (14.0, 7.0)] {
        ui.painter().line_segment([at(3.0, y), at(knob - 2.4, y)], line);
        ui.painter().circle_stroke(at(knob, y), 2.4, line);
        ui.painter().line_segment([at(knob + 2.4, y), at(17.0, y)], line);
    }
    focus_ring(ui, &response);
    let response = response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Settings");
    if response.clicked() {
        actions.push(Action::Go(Page::Settings));
    }
}

/// A line along the bottom of the window for what the player should know about
/// everything above it.
pub fn footer(ui: &Ui, add: impl FnOnce(&mut Ui)) {
    let window = ui.ctx().content_rect();
    layer(ui, "footer", window.with_min_y(window.bottom() - FOOTER), |ui, bar| {
        ui.painter().rect_filled(bar, 0, BG);
        ui.painter().hline(bar.x_range(), bar.top() + 0.5, Stroke::new(1.0, Color32::from_white_alpha(26)));
        let row = bar.shrink2(vec2(MARGIN, 0.0));
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)));
        add(ui);
    });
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
