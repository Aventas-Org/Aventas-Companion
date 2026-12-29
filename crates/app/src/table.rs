//! A plain data table: painted rows, right-aligned figures, whole-row clicks.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Rect, Role, Sense, Stroke, Ui, Vec2, WidgetInfo,
    pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use aventas_core::model::{MatchResult, RankRef};
use aventas_core::rank;

use crate::art;
use crate::format;
use crate::state::Sort;
use crate::theme::{self, HOVER, LINE, MUTED, PANEL, TEXT};
use crate::widgets::{focus_ring, result_color};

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
    /// Someone in a match, by agent unless they may be named.
    Player {
        agent: String,
        name: Option<String>,
        you: bool,
        /// An honour written after the name.
        mark: Option<&'static str>,
    },
    /// Larger, with the agent's role underneath.
    AgentCard(String),
    Map(String),
    /// The map's picture across the whole cell, with its name on top.
    MapCard(String),
    Rank(RankRef),
    /// The best figure of its kind in the table's match.
    Best(String),
    /// A figure that is good or bad news.
    Tinted(String, Color32),
    /// What was played and how it went. Turns its row into a card.
    Game {
        map: String,
        agent: String,
        result: MatchResult,
        mode: String,
    },
}

impl Cell {
    fn content(&self) -> String {
        match self {
            Self::Text(s) | Self::Muted(s) | Self::Name(s) | Self::Number(s) => s.clone(),
            Self::Agent(s) | Self::AgentCard(s) | Self::Map(s) | Self::MapCard(s) => s.clone(),
            Self::Player { agent, name: Some(name), .. } => format!("{name} ({agent})"),
            Self::Player { agent, .. } => agent.clone(),
            Self::Best(s) => s.clone(),
            Self::Marked(s, _) => (*s).to_owned(),
            Self::Rank(r) => rank::label(r),
            Self::Tinted(s, _) => s.clone(),
            Self::Game { map, agent, result, mode } => {
                format!("{} on {map} as {agent}, {}", format::result(*result), format::title_case(mode))
            }
        }
    }

    /// The same for a screen reader, with what only the drawing shows.
    fn spoken(&self) -> String {
        match self {
            Self::Player { mark: Some(mark), .. } => format!("{}, {mark}", self.content()),
            Self::Best(s) => format!("{s}, best in the match"),
            _ => self.content(),
        }
    }

    fn height(&self) -> f32 {
        match self {
            Self::MapCard(_) => 64.0,
            Self::Game { .. } => 58.0,
            Self::AgentCard(_) => 56.0,
            Self::Agent(_) | Self::Player { .. } | Self::Map(_) | Self::Rank(_) => 42.0,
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
            Self::Agent(name) | Self::Player { agent: name, .. } => {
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
            Self::Player { you: true, .. } => (theme::semibold(14.0), TEXT),
            Self::Name(_) | Self::Agent(_) | Self::Player { .. } | Self::Map(_) => (theme::medium(14.0), TEXT),
            Self::AgentCard(_) => (theme::semibold(15.0), TEXT),
            Self::MapCard(_) => (theme::semibold(17.0), TEXT),
            Self::Tinted(_, color) => (theme::number(14.0), *color),
            Self::Game { .. } => (theme::semibold(15.0), TEXT),
            Self::Number(_) | Self::Best(_) => (theme::number(14.0), TEXT),
        }
    }
}

const PAD: f32 = 8.0;
const CARD_GAP: f32 = 6.0;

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

/// Map picture fading into the card, agent, map name, then the result in words.
fn game(ui: &Ui, cell: Rect, map: &str, agent: &str, result: MatchResult, mode: &str, hovered: bool) {
    let ground = if hovered { HOVER } else { PANEL };
    let card = cell.expand2(vec2(PAD, 0.0));
    let strip = card.with_max_x(card.left() + card.width().min(260.0));
    if art::map_strip(ui, strip, map, CornerRadius { ne: 0, se: 0, ..theme::RADIUS }) {
        let clear = ground.gamma_multiply(0.45);
        art::wash(ui, strip.with_min_x(strip.left() + 6.0), clear, ground);
    }
    // The bar repeats what the words say, for scanning down the list.
    let bar = Rect::from_min_size(card.min + vec2(0.0, 10.0), vec2(4.0, card.height() - 20.0));
    ui.painter().rect_filled(bar, CornerRadius { nw: 0, sw: 0, ne: 2, se: 2 }, result_color(result));
    let icon = Rect::from_center_size(pos2(card.left() + 36.0, card.center().y), Vec2::splat(38.0));
    art::agent_icon(ui, icon, agent);
    let words = Rect::from_min_max(pos2(icon.right() + 12.0, card.top()), card.max);
    let middle = card.center().y;
    paint(ui, words.with_max_y(middle + 2.0).translate(vec2(0.0, 3.0)), map, theme::semibold(15.0), TEXT, false);
    let line = format!("{}, {}", format::result(result), format::title_case(mode));
    paint(ui, words.with_min_y(middle - 1.0).translate(vec2(0.0, -2.0)), &line, theme::body(12.0), TEXT, false);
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
                    columns.iter().zip(row).map(|(c, v)| format!("{} {}", c.title, v.spoken())).collect();
                WidgetInfo::labeled(kind, true, words.join(", "))
            });
            let card = row.iter().any(|cell| matches!(cell, Cell::Game { .. }));
            let hovered = clickable && response.hovered();
            if row.iter().any(|cell| matches!(cell, Cell::Player { you: true, .. })) {
                ui.painter().rect_filled(rect, theme::RADIUS, PANEL);
            }
            if card || hovered {
                let shape = if card { rect.with_max_y(rect.bottom() - CARD_GAP) } else { rect };
                ui.painter().rect_filled(shape, theme::RADIUS, if hovered { HOVER } else { PANEL });
            }
            for ((column, cell), value) in columns
                .iter()
                .zip(cells(if card { rect.with_max_y(rect.bottom() - CARD_GAP) } else { rect }, columns))
                .zip(row)
            {
                if let Cell::Game { map, agent, result, mode } = value {
                    game(ui, cell, map, agent, *result, mode, hovered);
                    continue;
                }
                let (font, color) = value.style();
                let area = value.picture(ui, cell, clickable && response.hovered());
                let words = value.content();
                let wide = |font: &FontId| ui.painter().layout_no_wrap(words.clone(), font.clone(), color).size().x;
                if matches!(value, Cell::Best(_)) {
                    let back = vec2(wide(&font) + 14.0, 24.0);
                    let back = Rect::from_center_size(area.right_center() - vec2(back.x / 2.0 - 7.0, 0.0), back);
                    ui.painter().rect_filled(back, 7, theme::accent(ui.ctx()).gamma_multiply(0.32));
                }
                if let Cell::Player { mark: Some(mark), .. } = value {
                    let ink = theme::accent(ui.ctx());
                    let mark = ui.painter().layout_no_wrap((*mark).to_owned(), theme::semibold(12.0), ink);
                    let at = pos2(area.left() + wide(&font) + 10.0, area.center().y - mark.size().y / 2.0);
                    if at.x + mark.size().x <= area.right() {
                        ui.painter().galley(at, mark, ink);
                    }
                }
                paint(ui, area, &words, font, color, column.right);
            }
            if !card {
                ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, LINE.gamma_multiply(0.6)));
            }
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
