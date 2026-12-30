use aventas_core::model::Insight;
use eframe::egui::{Color32, Stroke, Ui};

use super::last_played;
use crate::state::{Action, Data};
use crate::theme::{self, MUTED, SOFT, TEXT};
use crate::widgets::{display, lane, message, remote, section, set, text};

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
    set(ui, last_played(data, 2));
    lane(ui, |ui| {
        remote(ui, &data.insights, actions, |ui, found, _| {
            if found.insights.is_empty() {
                message(ui, "No insights yet", "They appear after about ten competitive matches.", |_| {});
                return;
            }
            ui.label(display("What your matches say", 60.0));
            ui.label(text(
                "Worked out from your own competitive matches, with the numbers behind each one.",
                theme::body(16.0),
                SOFT,
            ));
            for (key, name) in GROUPS {
                group(ui, name, found.insights.iter().filter(|i| i.category == key).collect());
            }
            // Anything the website adds later still shows.
            let known = |insight: &&Insight| !GROUPS.iter().any(|(key, _)| insight.category == *key);
            group(ui, "More", found.insights.iter().filter(known).collect());
        });
    });
}

fn group(ui: &mut Ui, name: &str, insights: Vec<&Insight>) {
    if insights.is_empty() {
        return;
    }
    section(ui, name);
    for insight in insights {
        let y = ui.cursor().top();
        ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, Color32::from_white_alpha(30)));
        ui.add_space(14.0);
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.label(text(&insight.title, theme::semibold(20.0), TEXT));
        ui.label(text(&insight.body, theme::body(15.0), SOFT));
        let basis = insight.stat.replace(" \u{b7} ", ", ").replace('\u{394}', "difference");
        ui.label(text(basis, theme::body(13.0), MUTED));
        ui.add_space(14.0);
    }
}
