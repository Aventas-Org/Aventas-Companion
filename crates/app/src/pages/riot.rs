//! Connecting VALORANT. It happens on the website; the app only says how it
//! stands and shows the way.

use eframe::egui::Ui;

use crate::state::{Action, Data, Fetching};
use crate::theme::{self, NOTICE, TEXT};
use crate::widgets::{muted, primary, quiet, text};

/// What a member without matches should know.
pub fn first_step(data: &Data) -> &'static str {
    match &data.riot.data {
        Some(riot) if riot.linked => {
            "VALORANT is connected. Your ranked and unrated matches appear here as they arrive from Riot."
        }
        Some(riot) if riot.available => "Connect your VALORANT account and your matches will appear here.",
        _ => "Your account is ready. Matches will appear here once Riot approves connecting VALORANT accounts.",
    }
}

/// The button for someone who can connect and hasn't. Says whether it's there.
pub fn connect(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) -> bool {
    let wanted = data.riot.data.as_ref().is_some_and(|riot| riot.available && !riot.linked);
    if wanted && primary(ui, "Connect VALORANT").clicked() {
        actions.push(Action::ManageRiot);
    }
    wanted
}

pub fn settings(ui: &mut Ui, data: &Data, actions: &mut Vec<Action>) {
    let Some(riot) = &data.riot.data else {
        let words = data.riot.error.as_ref().map_or("Checking\u{2026}".into(), ToString::to_string);
        muted(ui, words);
        return;
    };
    if riot.linked {
        let name = match (&riot.riot_id, &riot.tagline) {
            (Some(name), Some(tagline)) => format!("Connected as {name}#{tagline}"),
            _ => "Connected".into(),
        };
        ui.label(text(name, theme::medium(14.0), TEXT));
        match &data.fetching {
            Fetching::Going(0) => _ = muted(ui, "Looking for new matches\u{2026}"),
            Fetching::Going(count) => _ = muted(ui, format!("Fetching your matches, {count} so far\u{2026}")),
            Fetching::Failed(error) => _ = ui.label(text(error.to_string(), theme::body(14.0), NOTICE)),
            Fetching::Idle => {}
        }
        if quiet(ui, "Manage or disconnect on the website").clicked() {
            actions.push(Action::ManageRiot);
        }
    } else if riot.available {
        muted(ui, "Fills your stats with your own ranked and unrated matches. You sign in on Riot's page.");
        connect(ui, data, actions);
    } else {
        muted(ui, "Connecting your account opens once Riot approves Aventas Companion.");
    }
}
