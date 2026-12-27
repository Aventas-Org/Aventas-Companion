//! Numbers and dates as players read them.

use aventas_core::model::{Match, MatchResult};
use chrono::{DateTime, Datelike, Local, TimeZone};

pub const MINUS: char = '\u{2212}';

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn local(ms: i64) -> Option<DateTime<Local>> {
    Local.timestamp_millis_opt(ms).single()
}

/// "Today 14:20", "Yesterday 09:05", "12 Dec", or "12 Dec 2025" for past years.
pub fn day(ms: i64, now: i64) -> String {
    let (Some(then), Some(now)) = (local(ms), local(now)) else { return "Unknown".into() };
    match now.date_naive().signed_duration_since(then.date_naive()).num_days() {
        0 => then.format("Today %H:%M").to_string(),
        1 => then.format("Yesterday %H:%M").to_string(),
        _ if then.format("%Y").to_string() == now.format("%Y").to_string() => then.format("%-d %b").to_string(),
        _ => then.format("%-d %b %Y").to_string(),
    }
}

/// "today", "yesterday" or the date, for the end of a phrase.
pub fn recent(ms: i64, now: i64) -> String {
    match day_number(now) - day_number(ms) {
        0 => "today".into(),
        1 => "yesterday".into(),
        _ => date(ms, now),
    }
}

/// The local calendar day as a running number, for counting days in a row.
pub fn day_number(ms: i64) -> i64 {
    local(ms).map_or(0, |t| i64::from(t.date_naive().num_days_from_ce()))
}

/// "12 Dec", or "12 Dec 2025" for past years.
pub fn date(ms: i64, now: i64) -> String {
    let (Some(then), Some(now)) = (local(ms), local(now)) else { return "Unknown".into() };
    then.format(if then.year() == now.year() { "%-d %b" } else { "%-d %b %Y" }).to_string()
}

/// "20:14"
pub fn clock(ms: i64) -> String {
    local(ms).map_or_else(|| "Unknown".into(), |t| t.format("%H:%M").to_string())
}

pub fn month(ms: i64) -> String {
    local(ms).map_or_else(|| "Unknown".into(), |t| t.format("%b %Y").to_string())
}

pub fn full_date(ms: i64) -> String {
    local(ms).map_or_else(|| "Unknown date".into(), |t| t.format("%A %-d %B %Y, %H:%M").to_string())
}

pub fn ago(ms: i64, now: i64) -> String {
    match (now - ms).max(0) / 60_000 {
        0 => "just now".into(),
        m @ 1..60 => format!("{m} min ago"),
        m @ 60..1440 => format!("{} h ago", m / 60),
        m => format!("{} d ago", m / 1440),
    }
}

pub fn int(value: f64) -> String {
    format!("{value:.0}")
}

pub fn ratio(value: f64) -> String {
    format!("{value:.2}")
}

pub fn percent(value: f64) -> String {
    format!("{value:.0}%")
}

/// A change with an explicit sign, or `None` when it rounds to nothing.
pub fn signed(value: f64, decimals: usize, unit: &str) -> Option<String> {
    let size = format!("{:.decimals$}", value.abs());
    if size.chars().all(|c| c == '0' || c == '.') {
        return None;
    }
    Some(format!("{}{size}{unit}", if value < 0.0 { MINUS } else { '+' }))
}

pub fn result(result: MatchResult) -> &'static str {
    match result {
        MatchResult::Victory => "Win",
        MatchResult::Defeat => "Loss",
        MatchResult::Other => "Draw",
    }
}

pub fn score(game: &Match) -> String {
    format!("{}\u{2013}{}", game.rounds_won, game.rounds_lost)
}

pub fn title_case(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_and_rounding() {
        assert_eq!(signed(0.27, 2, "").as_deref(), Some("+0.27"));
        assert_eq!(signed(-9.6, 0, "%").as_deref(), Some("\u{2212}10%"));
        assert_eq!(signed(-0.001, 2, ""), None);
        assert_eq!(signed(0.0, 0, ""), None);
    }

    #[test]
    fn relative_times() {
        let now = 1_800_000_000_000;
        assert_eq!(ago(now + 5_000, now), "just now");
        assert_eq!(ago(now - 59 * 60_000, now), "59 min ago");
        assert_eq!(ago(now - 25 * 3_600_000, now), "1 d ago");
        assert!(day(now, now).starts_with("Today"));
    }
}
