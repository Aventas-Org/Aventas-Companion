//! A plain data table: painted rows, right-aligned figures, whole-row clicks.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Rect, Role, Sense, Stroke, Ui, WidgetInfo, pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use crate::state::Sort;
use crate::theme::{self, HOVER, LINE, MUTED, TEXT};
use crate::widgets::focus_ring;

pub struct Column {
    pub title: &'static str,
    /// Share of the table width.
    pub weight: f32,
    pub right: bool,
}

pub const fn left(title: &'static str, weight: f32) -> Column {
    Column { title, weight, right: false }
}

pub const fn right(title: &'static str, weight: f32) -> Column {
    Column { title, weight, right: true }
}

pub enum Cell {
    Text(String),
    Muted(String),
    Name(String),
    Number(String),
    /// A word with a colour key beside it.
    Marked(&'static str, Color32),
}

impl Cell {
    fn content(&self) -> &str {
        match self {
            Self::Text(s) | Self::Muted(s) | Self::Name(s) | Self::Number(s) => s,
            Self::Marked(s, _) => s,
        }
    }

    fn style(&self) -> (FontId, Color32) {
        match self {
            Self::Text(_) | Self::Marked(..) => (theme::body(14.0), TEXT),
            Self::Muted(_) => (theme::body(14.0), MUTED),
            Self::Name(_) => (theme::medium(14.0), TEXT),
            Self::Number(_) => (theme::number(14.0), TEXT),
        }
    }
}

const ROW: f32 = 36.0;
const PAD: f32 = 8.0;

fn cells(rect: Rect, columns: &[Column]) -> Vec<Rect> {
    let total: f32 = columns.iter().map(|c| c.weight).sum();
    let mut x = rect.left();
    columns
        .iter()
        .map(|column| {
            let width = rect.width() * column.weight / total;
            let cell = Rect::from_min_size(pos2(x, rect.top()), vec2(width, rect.height()));
            x += width;
            cell.shrink2(vec2(PAD, 0.0))
        })
        .collect()
}

fn paint(ui: &Ui, cell: Rect, value: &str, font: FontId, color: Color32, right: bool) {
    let mut job = LayoutJob::simple_singleline(value.to_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width(cell.width());
    let galley = ui.painter().layout_job(job);
    let x = if right { cell.right() - galley.size().x } else { cell.left() };
    ui.painter().galley(pos2(x, cell.center().y - galley.size().y / 2.0), galley, color);
}

/// Draws the table and returns the index of a clicked row. With `sort`, column
/// headings become buttons that update it.
pub fn show(
    ui: &mut Ui,
    id: &str,
    columns: &[Column],
    mut sort: Option<&mut Sort>,
    rows: &[Vec<Cell>],
    clickable: bool,
) -> Option<usize> {
    let mut clicked = None;
    ui.push_id(id, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let width = ui.available_width();
        let (head, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
        for (index, (column, cell)) in columns.iter().zip(cells(head, columns)).enumerate() {
            let mut color = MUTED;
            if let Some(sort) = sort.as_deref_mut() {
                let response = ui.interact(cell, ui.scope_id().with(("head", index)), Sense::click());
                let active = sort.column == index;
                response.widget_info(|| {
                    WidgetInfo::selected(Role::Button, true, active, format!("Sort by {}", column.title))
                });
                if response.clicked() {
                    *sort = Sort { column: index, descending: if active { !sort.descending } else { index != 0 } };
                }
                if active || response.hovered() {
                    color = TEXT;
                }
                if active {
                    // The rule under the sorted heading: top of the list is at
                    // this end, so a caret says which way it runs.
                    let y = head.center().y;
                    let x = if column.right { cell.right() + 7.0 } else { cell.left() - 6.0 };
                    let d = if sort.descending { 2.5 } else { -2.5 };
                    ui.painter()
                        .line(vec![pos2(x - 3.0, y - d), pos2(x, y + d), pos2(x + 3.0, y - d)], Stroke::new(1.5, TEXT));
                }
                focus_ring(ui, &response);
                response.on_hover_cursor(CursorIcon::PointingHand);
            }
            paint(ui, cell, column.title, theme::body(13.0), color, column.right);
        }
        ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, LINE));

        for (index, row) in rows.iter().enumerate() {
            let sense = if clickable { Sense::click() } else { Sense::hover() };
            let (rect, response) = ui.allocate_exact_size(vec2(width, ROW), sense);
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let kind = if clickable { Role::Button } else { Role::Label };
            response.widget_info(|| {
                let words: Vec<_> =
                    columns.iter().zip(row).map(|(c, v)| format!("{} {}", c.title, v.content())).collect();
                WidgetInfo::labeled(kind, true, words.join(", "))
            });
            if clickable && response.hovered() {
                ui.painter().rect_filled(rect, CornerRadius::same(4), HOVER);
            }
            for ((column, cell), value) in columns.iter().zip(cells(rect, columns)).zip(row) {
                let (font, color) = value.style();
                let mut area = cell;
                if let Cell::Marked(_, mark) = value {
                    let key = Rect::from_center_size(pos2(cell.left() + 2.0, cell.center().y), vec2(4.0, 16.0));
                    ui.painter().rect_filled(key, CornerRadius::same(2), *mark);
                    area.min.x += 12.0;
                }
                paint(ui, area, value.content(), font, color, column.right);
            }
            ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, LINE.gamma_multiply(0.6)));
            focus_ring(ui, &response);
            if clickable {
                if response.clicked() {
                    clicked = Some(index);
                }
                response.on_hover_cursor(CursorIcon::PointingHand);
            }
        }
    });
    clicked
}

pub fn empty_row(ui: &mut Ui, message: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW * 2.0), Sense::hover());
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        message,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
        MUTED,
    );
}
