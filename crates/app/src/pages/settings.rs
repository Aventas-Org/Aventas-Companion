use aventas_core::settings::Settings;
use aventas_core::{SITE, VERSION, update};
use eframe::egui::{Rect, Ui, pos2, vec2};

use super::card::resting;
use super::{last_played, riot};
use crate::app::Update;
use crate::foil::{self, Finish};
use crate::state::{Action, Data, Page};
use crate::theme::{self, MUTED, NOTICE, TEXT};
use crate::widgets::{PAGE_TOP, display, lane, muted, primary, quiet, secondary, section, set, switch, text};
use crate::{chrome, format, stage};

/// What the page has to say about how things are going.
pub struct Notes<'a> {
    pub discord: Option<&'a str>,
    pub problem: Option<&'a str>,
}

pub fn settings(
    ui: &mut Ui,
    data: &Data,
    sample_exit: Option<(&str, Action)>,
    settings: &mut Settings,
    update: &Update,
    notes: Notes<'_>,
    actions: &mut Vec<Action>,
) {
    // The player's own card stands beside the switches, or whoever they play.
    let window = ui.clip_rect();
    let stand = Rect::from_min_max(
        pos2(window.left() + window.width() * 0.7, window.top() + PAGE_TOP),
        window.max - vec2(chrome::MARGIN, 40.0),
    );
    let place = foil::fit(stand).scale_from_center(0.9);
    match (&data.card.front, &data.dashboard.data) {
        (Some(_), Some(dashboard)) => {
            let rank = &dashboard.player.current_rank;
            let light = Finish::of(rank).color;
            stage::set_light(ui, light);
            stage::glow(ui, place.center(), vec2(window.width() * 0.4, window.height() * 0.8), light, 0.35);
            stage::motes(ui, window.with_min_x(window.center().x), light);
            if resting(ui, data, rank, place) == Some(true) {
                actions.push(Action::Go(Page::Card));
            }
        }
        _ => set(ui, last_played(data, 0)),
    }
    lane(ui, |ui| page(ui, data, sample_exit, settings, update, notes, actions));
}

fn page(
    ui: &mut Ui,
    data: &Data,
    sample_exit: Option<(&str, Action)>,
    settings: &mut Settings,
    update: &Update,
    notes: Notes<'_>,
    actions: &mut Vec<Action>,
) {
    if let Some(notice) = notes.problem {
        ui.label(text(notice, theme::body(14.0), NOTICE));
    }

    ui.label(display("Account", 28.0));
    ui.add_space(6.0);
    if let Some((label, action)) = sample_exit {
        muted(ui, "You're viewing sample data, not your own matches.");
        if primary(ui, label).clicked() {
            actions.push(action);
        }
    } else {
        if let Some(profile) = &data.profile.data {
            ui.label(text(format!("Signed in as {}", profile.player.riot_id), theme::medium(14.0), TEXT));
            ui.add_space(8.0);
            let mut public = profile.meta.is_public;
            if switch(
                ui,
                &mut public,
                "Public profile",
                "Lets anyone find you in player search and see your rank, averages, top agents and top maps.",
            ) {
                actions.push(Action::SetPublic(public));
            }
        }
        ui.horizontal(|ui| {
            if secondary(ui, "Sign out").clicked() {
                actions.push(Action::SignOut);
            }
            if quiet(ui, "Manage account on the website").clicked() {
                ui.ctx().open_url(eframe::egui::OpenUrl::new_tab(format!("{SITE}/dashboard")));
            }
        });
    }

    if data.profile.data.as_ref().is_some_and(|p| !p.meta.is_demo) {
        section(ui, "VALORANT account");
        riot::settings(ui, data, actions);
    }

    pro(ui, data);

    section(ui, "Window and startup");
    ui.add_space(4.0);
    let mut changed = switch(
        ui,
        &mut settings.close_to_tray,
        "Keep running in the tray",
        "Closing the window leaves Companion in the notification area. Quit from its icon there.",
    );
    changed |= switch(
        ui,
        &mut settings.start_with_windows,
        "Start with Windows",
        "Opens quietly in the notification area when you sign in to Windows.",
    );
    changed |= play(ui, settings);
    changed |= weekly(ui, settings);
    changed |= discord(ui, settings);
    if let Some(status) = notes.discord {
        muted(ui, status);
        ui.add_space(8.0);
        // The connection changes on its own while this is being read.
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }
    if quiet(ui, "Show an example recap").clicked() {
        actions.push(Action::ShowExampleRecap);
    }
    if changed {
        actions.push(Action::SettingsChanged);
    }

    section(ui, "Updates");
    ui.label(text(format!("Version {VERSION}"), theme::medium(14.0), TEXT));
    if update::enabled() {
        if switch(
            ui,
            &mut settings.check_updates,
            "Tell me about new versions",
            "Companion looks when it opens and every hour. It only updates when you say so.",
        ) {
            actions.push(Action::SettingsChanged);
        }
        ui.horizontal(|ui| match update {
            Update::Available(release) | Update::Failed(Some(release), _) => {
                if primary(ui, &format!("Install {} now", release.version)).clicked() {
                    actions.push(Action::InstallUpdate);
                }
            }
            Update::Checking => _ = muted(ui, "Checking\u{2026}"),
            Update::Downloading => _ = muted(ui, "Downloading\u{2026}"),
            Update::Idle | Update::Latest | Update::Failed(None, _) => {
                if secondary(ui, "Check for updates").clicked() {
                    actions.push(Action::CheckForUpdate);
                }
                if matches!(update, Update::Latest) {
                    muted(ui, "You have the latest version.");
                }
            }
        });
        if let Update::Failed(_, error) = update {
            ui.label(text(error.to_string(), theme::body(14.0), NOTICE));
        }
    } else {
        muted(ui, "This is a development build, so it doesn't receive updates.");
    }

    section(ui, "About");
    ui.vertical(|ui| {
        ui.set_max_width(ui.available_width().min(640.0));
        muted(ui, "Agent, map and rank pictures come from valorant-api.com, an unofficial community project.");
        ui.label(text(
            "Aventas Companion isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc.",
            theme::body(13.0),
            MUTED,
        ));
    });
}

/// Noticing the game, and what follows when it closes.
pub(super) fn play(ui: &mut Ui, settings: &mut Settings) -> bool {
    let mut changed = switch(
        ui,
        &mut settings.watch_game,
        "Refresh after you play",
        "Notices when VALORANT closes and refreshes your stats. It only looks at the names of running programs, never the game itself.",
    );
    changed |= ui
        .add_enabled_ui(settings.watch_game, |ui| {
            switch(
                ui,
                &mut settings.recap,
                "Show a recap after you play",
                "A small window with your results and RR change, once your new matches have arrived.",
            )
        })
        .inner;
    changed
}

pub(super) fn weekly(ui: &mut Ui, settings: &mut Settings) -> bool {
    switch(
        ui,
        &mut settings.weekly_recap,
        "Show a weekly recap",
        "The same small window once a week, from Monday, with how the week before went.",
    )
}

/// Discord only offers this on Windows.
pub(super) fn discord(ui: &mut Ui, settings: &mut Settings) -> bool {
    aventas_core::discord::available()
        && ui
            .add_enabled_ui(settings.watch_game, |ui| {
                switch(
                    ui,
                    &mut settings.discord,
                    "Show on Discord while you play",
                    "Your Discord status says you're playing VALORANT with Aventas Companion. It never includes your rank or stats.",
                )
            })
            .inner
}

fn pro(ui: &mut Ui, data: &Data) {
    let Some(pro) = &data.pro.data else { return };
    section(ui, "Aventas Pro");
    let link = if pro.active {
        let until = pro.until.map_or_else(String::new, |until| format!(" until {}", format::date(until, 0)));
        ui.label(text(format!("Active{until}"), theme::medium(14.0), TEXT));
        let look = &pro.prefs;
        let picked: Vec<_> = [
            look.accent.as_deref().map(|name| format!("{} accent", format::title_case(name))),
            look.title.clone(),
            look.badge_name().map(|name| format!("{name} badge")),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !picked.is_empty() {
            muted(ui, format!("Your look: {}.", picked.join(", ")));
        }
        "Change your look on the website"
    } else {
        muted(ui, "Adds the reasons behind every match score, and your own colour, title and badge.");
        "About Aventas Pro"
    };
    if quiet(ui, link).clicked() {
        ui.ctx().open_url(eframe::egui::OpenUrl::new_tab(format!("{SITE}/tracker/pro")));
    }
}
