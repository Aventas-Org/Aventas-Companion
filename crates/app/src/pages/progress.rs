use aventas_core::model::{Analytics, Progress, RankSnapshot, WindowSummary};
use eframe::egui::Ui;

use super::last_played;
use super::overview::insights;
use crate::state::{Action, Data, Page, View};
use crate::table::{self, Cell, left, right};
use crate::theme::{self, LOSS, TEXT, WIN};
use crate::widgets::{header, message, period_picker, quiet, remote, section, segmented, text};
use crate::{charts, format};

pub fn progress(ui: &mut Ui, data: &Data, view: &View, now: i64, actions: &mut Vec<Action>) {
    header(ui, "Progress", last_played(data, 2));
    remote(ui, &data.progress, actions, |ui, progress, actions| {
        if progress.series.is_empty() && progress.rank_history.is_empty() {
            message(ui, "No matches yet", "Play a competitive match and your progress will start here.", |_| {});
            return;
        }
        if !progress.rank_history.is_empty() {
            climb(ui, &progress.rank_history, view.whole_climb, 300.0, now, actions);
        }
        comparison(ui, progress);
        section(ui, "RR match by match");
        period_picker(ui, view.period, actions);
        if let Some(id) = charts::rr_by_match(ui, &progress.series, 190.0, now) {
            actions.push(Action::Go(Page::Match(id)));
        }
        if let Some(analytics) = &data.analytics.data {
            records(ui, analytics, now, actions);
        }
        if let Some(found) = data.insights.data.as_ref().filter(|i| !i.insights.is_empty()) {
            section(ui, "What stands out");
            insights(ui, &found.insights[..found.insights.len().min(3)]);
            if quiet(ui, "All insights").clicked() {
                actions.push(Action::Go(Page::Insights));
            }
        }
    });
}

/// Rank over time, with a choice between lately and the whole climb.
pub(super) fn climb(
    ui: &mut Ui,
    history: &[RankSnapshot],
    whole: bool,
    height: f32,
    now: i64,
    actions: &mut Vec<Action>,
) {
    let recent = charts::lately(history, now);
    ui.horizontal(|ui| {
        ui.label(text("Rank over time", theme::semibold(18.0), TEXT).extra_letter_spacing(-0.4));
        if recent.len() < history.len() {
            ui.add_space(8.0);
            if let Some(whole) = segmented(ui, whole, &[(false, "3 months"), (true, "Everything")]) {
                actions.push(Action::ShowWholeClimb(whole));
            }
        }
    });
    ui.add_space(6.0);
    charts::rank_history(ui, if whole { history } else { recent }, height);
}

type Metric = (&'static str, fn(&WindowSummary) -> f64, fn(f64) -> String, usize, &'static str);

fn comparison(ui: &mut Ui, progress: &Progress) {
    let (now, before) = (&progress.comparison.current, &progress.comparison.previous);
    if now.games == 0 || before.games == 0 {
        return;
    }
    section(ui, "Last 10 against the 10 before");
    let metrics: [Metric; 5] = [
        ("Win rate", |w| w.win_rate, format::percent, 0, " pts"),
        ("K/D", |w| w.kd, format::ratio, 2, ""),
        ("Combat score", |w| w.acs, format::int, 0, ""),
        ("Damage per round", |w| w.adr, format::int, 0, ""),
        ("Headshots", |w| w.headshot_percent, format::percent, 0, " pts"),
    ];
    let rows: Vec<_> = metrics
        .iter()
        .map(|(name, value, show, decimals, unit)| {
            let (a, b) = (value(now), value(before));
            vec![
                Cell::Name((*name).into()),
                Cell::Number(show(b)),
                Cell::Number(show(a)),
                match format::signed(a - b, *decimals, unit) {
                    Some(change) => Cell::Tinted(change, if a > b { WIN } else { LOSS }),
                    None => Cell::Muted("No change".into()),
                },
            ]
        })
        .collect();
    let columns = [left("", 1.6), right("Previous 10", 1.0), right("Last 10", 1.0), right("Change", 1.0)];
    table::show(ui, "comparison", &columns, None, &rows, false);
}

fn records(ui: &mut Ui, analytics: &Analytics, now: i64, actions: &mut Vec<Action>) {
    if !analytics.records.is_empty() {
        section(ui, "Personal bests");
        let rows: Vec<_> = analytics
            .records
            .iter()
            .map(|record| {
                let value = match record.format.as_str() {
                    "percent" => format::percent(record.value),
                    "decimal" => format::ratio(record.value),
                    _ => format::int(record.value),
                };
                vec![
                    Cell::Name(record.metric.clone()),
                    Cell::Number(value),
                    Cell::Text(format!("{} on {}", record.agent, record.map)),
                    Cell::Muted(format::day(record.played_at, now)),
                ]
            })
            .collect();
        let columns = [left("Record", 1.6), right("Best", 0.8), left("Match", 1.6), right("Played", 1.2)];
        if let Some(index) = table::show(ui, "records", &columns, None, &rows, true) {
            actions.push(Action::Go(Page::Match(analytics.records[index].match_id.clone())));
        }
    }
    let sessions: Vec<_> = analytics.sessions.iter().filter(|s| s.games > 0).collect();
    if !sessions.is_empty() {
        section(ui, "By time of day");
        let rows: Vec<_> = sessions
            .iter()
            .map(|slot| {
                vec![
                    Cell::Name(format::title_case(&slot.slot)),
                    Cell::Number(slot.games.to_string()),
                    Cell::Number(format::percent(slot.win_rate)),
                    Cell::Number(format::ratio(slot.kd)),
                    Cell::Number(format::int(slot.acs)),
                ]
            })
            .collect();
        let columns = [
            left("Time", 1.4),
            right("Played", 0.8),
            right("Win rate", 0.8),
            right("K/D", 0.8),
            right("Combat score", 1.0),
        ];
        table::show(ui, "sessions", &columns, None, &rows, false);
    }
}
