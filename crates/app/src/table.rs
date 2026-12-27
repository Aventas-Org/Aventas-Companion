//! A plain data table: painted rows, right-aligned figures, whole-row clicks.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Rect, Role, Sense, Stroke, Ui, Vec2, WidgetInfo,
    pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use aventas_core::model::RankRef;
use aventas_core::rank;

use crate::art;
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
    Agent(String),
    /// Larger, with the agent's role underneath.
    AgentCard(String),
    Map(String),
    /// The map's picture across the whole cell, with its name on top.
    MapCard(String),
    Rank(RankRef),
}

impl Cell {
    fn content(&self) -> String {
        match self {
            Self::Text(s) | Self::Muted(s) | Self::Name(s) | Self::Number(s) => s.clone(),
            Self::Agent(s) | Self::AgentCard(s) | Self::Map(s) | Self::MapCard(s) => s.clone(),
            Self::Marked(s, _) => (*s).to_owned(),
            Self::Rank(r) => rank::label(r),
        }
    }

    fn height(&self) -> f32 {
        match self {
            Self::MapCard(_) => 64.0,
            Self::AgentCard(_) => 56.0,
            Self::Agent(_) | Self::Map(_) | Self::Rank(_) => 42.0,
            _ => 36.0,
        }
    }

    /// Paints any picture and returns the space left for the words.
    fn picture(&self, ui: &Ui, area: Rect, hovered: bool) -> Rect {
        let beside = |width: f32| Rect::from_min_max(pos2(area.left() + width + 10.0, area.top()), area.max);
        let at_left = |size| Rect::from_center_size(pos2(area.left() + size / 2.0, area.center().y), Vec2::splat(size));
        match self {
            Self::Marked(_, mark) => {
                let key = Rect::from_center_size(pos2(area.left() + 2.0, area.center().y), vec2(4.0, 16.0));
                ui.painter().rect_filled(key, CornerRadius::same(2), *mark);
                Rect::from_min_max(pos2(area.left() + 12.0, area.top()), area.max)
            }
            Self::Agent(name) => {
                art::agent_icon(ui, at_left(30.0), name);
                beside(30.0)
            }
            Self::AgentCard(name) => {
                art::agent_icon(ui, at_left(44.0), name);
                let mut words = beside(44.0);
                if let Some(role) = art::role(ui, name) {
                    let line = Rect::from_min_max(
                        pos2(words.left(), area.center().y),
                        pos2(words.right(), area.bottom() - 6.0),
                    );
                    paint(ui, line, &role, theme::body(12.0), MUTED, false);
                    words.max.y = area.center().y + 4.0;
                    words.min.y += 6.0;
                }
                words
            }
            // Too narrow for both: the name matters more.
            Self::Map(_) if area.width() < 112.0 => area,
            Self::Map(name) => {
                let strip = Rect::from_center_size(pos2(area.left() + 28.0, area.center().y), vec2(56.0, 28.0));
                ui.painter().rect_filled(strip, CornerRadius::same(4), theme::PANEL);
                art::map_strip(ui, strip, name, CornerRadius::same(4));
                beside(56.0)
            }
            Self::MapCard(name) => {
                let strip = area.expand2(vec2(PAD, -1.0));
                if art::map_strip(ui, strip, name, CornerRadius::ZERO) {
                    art::blend_strip(ui, strip.expand(0.5), hovered);
                }
                area
            }
            Self::Rank(rank) => {
                if art::rank_emblem(ui, at_left(28.0), rank) {
                    beside(28.0)
                } else {
                    area
                }
            }
            _ => area,
        }
    }

    fn style(&self) -> (FontId, Color32) {
        match self {
            Self::Text(_) | Self::Marked(..) | Self::Rank(_) => (theme::body(14.0), TEXT),
            Self::Muted(_) => (theme::body(14.0), MUTED),
            Self::Name(_) | Self::Agent(_) | Self::Map(_) => (theme::medium(14.0), TEXT),
            Self::AgentCard(_) => (theme::semibold(15.0), TEXT),
            Self::MapCard(_) => (theme::semibold(17.0), TEXT),
            Self::Number(_) => (theme::number(14.0), TEXT),
        }
    }
}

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
        // Headings may take two lines when the window is narrow.
        let measure = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 0.0));
        let titles: Vec<_> = columns
            .iter()
            .zip(cells(measure, columns))
            .map(|(column, cell)| {
                let mut job =
                    LayoutJob::simple(column.title.into(), theme::body(13.0), Color32::PLACEHOLDER, cell.width());
                job.wrap.max_rows = 2;
                job.halign = if column.right { Align::RIGHT } else { Align::LEFT };
                ui.painter().layout_job(job)
            })
            .collect();
        let tallest = titles.iter().map(|t| t.size().y).fold(0.0, f32::max);
        let (head, _) = ui.allocate_exact_size(vec2(width, tallest + 14.0), Sense::hover());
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
                    let y = head.bottom() - 15.0;
                    let x = if column.right { cell.right() + 7.0 } else { cell.left() - 6.0 };
                    let d = if sort.descending { 2.5 } else { -2.5 };
                    ui.painter()
                        .line(vec![pos2(x - 3.0, y - d), pos2(x, y + d), pos2(x + 3.0, y - d)], Stroke::new(1.5, TEXT));
                }
                focus_ring(ui, &response);
                response.on_hover_cursor(CursorIcon::PointingHand);
            }
            let title = titles[index].clone();
            let x = if column.right { cell.right() } else { cell.left() };
            ui.painter().galley(pos2(x, head.bottom() - 7.0 - title.size().y), title, color);
        }
        ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, LINE));

        for (index, row) in rows.iter().enumerate() {
            let height = row.iter().map(Cell::height).fold(0.0, f32::max);
            let sense = if clickable { Sense::click() } else { Sense::hover() };
            let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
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
                let area = value.picture(ui, cell, clickable && response.hovered());
                paint(ui, area, &value.content(), font, color, column.right);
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
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 72.0), Sense::hover());
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        message,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
        MUTED,
    );
}
