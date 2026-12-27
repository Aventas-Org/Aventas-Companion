use aventas_core::model::Insight;
use eframe::egui::{Align, Frame, Layout, Margin, Ui, vec2};

use super::last_played;
use crate::state::{Action, Data};
use crate::theme::{self, PANEL, SOFT, TEXT};
use crate::widgets::{header, message, muted, remote, section, text};

/// The website's groups, in its order.
const GROUPS: [(&str, &str); 7] = [
    ("performance", "Performance"),
    ("agents", "Agents"),
    ("maps", "Maps"),
    ("consistency", "Consistency"),
    ("progress", "Progress"),
    ("trends", "Trends"),
    ("improvement", "Improvement"),
];

pub fn all_insights(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    header(ui, "Insights", last_played(data, 2));
    remote(ui, &data.insights, actions, |ui, found, _| {
        if found.insights.is_empty() {
            message(ui, "No insights yet", "They appear after about ten competitive matches.", |_| {});
            return;
        }
        muted(ui, "Worked out from your own competitive matches, with the numbers behind each one.");
        for (key, name) in GROUPS {
            group(ui, name, found.insights.iter().filter(|i| i.category == key).collect());
        }
        // Anything the website adds later still shows.
        let known = |insight: &&Insight| !GROUPS.iter().any(|(key, _)| insight.category == *key);
        group(ui, "More", found.insights.iter().filter(known).collect());
    });
}

fn group(ui: &mut Ui, name: &str, insights: Vec<&Insight>) {
    if insights.is_empty() {
        return;
    }
    section(ui, name);
    let across = if ui.available_width() >= 760.0 { 2 } else { 1 };
    ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
    for row in insights.chunks(across) {
        ui.columns(across, |columns| {
            for (ui, insight) in columns.iter_mut().zip(row) {
                // Columns stretch every line of words to the full width.
                ui.with_layout(Layout::top_down(Align::Min), |ui| card(ui, insight));
            }
        });
    }
}

fn card(ui: &mut Ui, insight: &Insight) {
    Frame::new().fill(PANEL).corner_radius(theme::CARD).inner_margin(Margin::same(18)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(text(&insight.title, theme::semibold(16.0), TEXT));
        ui.label(text(&insight.body, theme::body(14.0), SOFT));
        muted(ui, insight.stat.replace(" \u{b7} ", ", ").replace('\u{394}', "difference"));
    });
}
