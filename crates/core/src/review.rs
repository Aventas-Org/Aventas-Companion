//! How one match compares with the player's own recent matches. The scoring and
//! wording are the website's (`src/companion/lib/match-review.mjs` and
//! `grind.mjs`), so both show the same review; `tests` hold it to their output.

use crate::model::{Match, MatchResult};

/// The baseline is this many matches before the reviewed one.
pub const BASELINE: usize = 20;
/// A stat has to move by this share of its baseline to be worth a mention.
const NOTABLE: f64 = 0.08;

struct Metric {
    label: &'static str,
    good: &'static str,
    bad: &'static str,
    value: fn(&Match) -> f64,
}

const METRICS: [Metric; 5] = [
    Metric {
        label: "Combat score",
        good: "You drove rounds with damage and impact.",
        bad: "Impact per round was below your usual level.",
        value: |m| m.acs,
    },
    Metric {
        label: "K/D",
        good: "You traded efficiently and stayed alive.",
        bad: "Deaths outpaced kills; look at first-contact positions.",
        value: Match::kd,
    },
    Metric {
        label: "Damage / round",
        good: "Consistent damage even in rounds without kills.",
        bad: "Low chip damage; take more utility-backed duels.",
        value: |m| m.adr,
    },
    Metric {
        label: "Headshot %",
        good: "Crosshair placement was sharp.",
        bad: "Headshot rate dipped; check crosshair height on entry.",
        value: |m| m.headshot_percent,
    },
    Metric {
        label: "Assists",
        good: "Your utility and trades set teammates up.",
        bad: "Few assists; coordinate utility with your entries.",
        value: |m| f64::from(m.assists),
    },
];

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub label: &'static str,
    /// Change from the baseline as a share of it.
    pub delta: f64,
    pub note: &'static str,
}

/// Earlier matches on the same agent or map.
#[derive(Debug, Clone, PartialEq)]
pub struct Context {
    pub games: usize,
    pub win_rate: f64,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Review {
    /// 0 to 100; 50 is a solid average match.
    pub score: u32,
    pub grade: char,
    /// Share of earlier matches this one beat. `None` for the first match.
    pub percentile: Option<u32>,
    /// How many matches the baseline is made of.
    pub sample: usize,
    pub verdict: String,
    pub strengths: Vec<Point>,
    pub focus: Vec<Point>,
    pub goal: String,
    pub on_agent: Option<Context>,
    pub on_map: Option<Context>,
}

pub fn score(game: &Match) -> u32 {
    let part = |value: f64, from: f64, span: f64| ((value - from) / span).clamp(0.0, 1.0);
    let result = match game.result {
        MatchResult::Victory => 1.0,
        MatchResult::Defeat => 0.0,
        MatchResult::Other => 0.5,
    };
    let total = part(game.acs, 100.0, 250.0) * 0.38
        + part(game.kd(), 0.4, 1.6) * 0.24
        + part(game.adr, 60.0, 120.0) * 0.14
        + part(game.headshot_percent, 10.0, 30.0) * 0.09
        + result * 0.15;
    (total * 100.0).round() as u32
}

pub fn grade(score: u32) -> char {
    match score {
        85.. => 'S',
        72.. => 'A',
        58.. => 'B',
        42.. => 'C',
        _ => 'D',
    }
}

fn mean(values: impl ExactSizeIterator<Item = f64>) -> Option<f64> {
    let count = values.len();
    (count > 0).then(|| values.sum::<f64>() / count as f64)
}

fn context(games: &[&Match]) -> Option<Context> {
    Some(Context {
        games: games.len(),
        win_rate: mean(games.iter().map(|m| if m.result == MatchResult::Victory { 100.0 } else { 0.0 }))?,
        score: mean(games.iter().map(|m| f64::from(score(m))))?,
    })
}

/// Reviews the match called `id`. `matches` may be in any order; only those
/// played before it count. `None` if it isn't among them.
pub fn review(matches: &[Match], id: &str) -> Option<Review> {
    let game = matches.iter().find(|m| m.id == id)?;
    // Newest first.
    let mut earlier: Vec<_> = matches.iter().filter(|m| m.played_at < game.played_at).collect();
    earlier.sort_by_key(|m| std::cmp::Reverse(m.played_at));
    let prior = &earlier[..earlier.len().min(BASELINE)];
    let score_now = score(game);

    let mut points: Vec<(&Metric, f64, f64)> = METRICS
        .iter()
        .filter_map(|metric| {
            let baseline = mean(prior.iter().map(|m| (metric.value)(m))).filter(|b| *b != 0.0)?;
            Some((metric, ((metric.value)(game) - baseline) / baseline.abs(), baseline))
        })
        .collect();
    points.sort_by(|a, b| b.1.total_cmp(&a.1));
    let strengths = points.iter().filter(|p| p.1 >= NOTABLE).take(2);
    let focus: Vec<_> = points.iter().rev().filter(|p| p.1 <= -NOTABLE).take(2).collect();

    let baseline = mean(prior.iter().map(|m| f64::from(score(m))));
    let difference = baseline.map(|b| f64::from(score_now) - b);
    let mut verdict = match difference {
        None => "First recorded game \u{2014} this sets your baseline.",
        Some(d) if d >= 15.0 => "A standout game well above your recent level.",
        Some(d) if d >= 5.0 => "Above your recent level.",
        Some(d) if d > -5.0 => "Right on your recent level.",
        Some(d) if d > -15.0 => "Below your recent level.",
        Some(_) => "A rough game well below your recent level.",
    }
    .to_owned();
    match (game.result, difference) {
        (MatchResult::Victory, Some(d)) if d < -5.0 => verdict += " The team carried this one.",
        (MatchResult::Defeat | MatchResult::Other, Some(d)) if d > 5.0 => {
            verdict += " You performed; the result did not follow."
        }
        _ => {}
    }
    let goal = match focus.first() {
        Some((metric, _, usual)) => {
            let decimals = if metric.label == "K/D" { 2 } else { 0 };
            format!("Next game: bring {} back to your {usual:.decimals$} average.", metric.label.to_lowercase())
        }
        None => {
            let hold = baseline.map_or(score_now, |b| score_now.max(b.round() as u32));
            format!("Next game: hold an Aventas Score of {hold}+ to keep this form.")
        }
    };
    let same = |matching: fn(&Match) -> &str| -> Vec<&Match> {
        earlier.iter().copied().filter(|m| matching(m) == matching(game)).collect()
    };
    let beaten = earlier.iter().filter(|m| score(m) < score_now).count() as f64;
    Some(Review {
        score: score_now,
        grade: grade(score_now),
        percentile: (!earlier.is_empty()).then(|| (beaten / earlier.len() as f64 * 100.0).round() as u32),
        sample: prior.len(),
        verdict,
        strengths: strengths.map(|p| Point { label: p.0.label, delta: p.1, note: p.0.good }).collect(),
        focus: focus.iter().map(|p| Point { label: p.0.label, delta: p.1, note: p.0.bad }).collect(),
        goal,
        on_agent: context(&same(|m| &m.agent)),
        on_map: context(&same(|m| &m.map)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Api;
    use crate::demo::Demo;
    use serde_json::Value;

    /// `reviews.json` is what the website's own code says about the sample
    /// matches, written by `scripts/capture-api-fixtures.ts`.
    #[test]
    fn agrees_with_the_website_on_every_sample_match() {
        let games = Api::new(Demo::default()).matches(0, 500).unwrap().matches;
        let expected: Vec<Value> = serde_json::from_str(include_str!("../fixtures/reviews.json")).unwrap();
        assert_eq!(expected.len(), games.len());
        for theirs in &expected {
            let id = theirs["id"].as_str().unwrap();
            let ours = review(&games, id).unwrap();
            assert_eq!(u64::from(ours.score), theirs["score"].as_u64().unwrap(), "{id}");
            assert_eq!(ours.grade.to_string(), theirs["grade"], "{id}");
            assert_eq!(ours.percentile.map(u64::from), theirs["percentile"].as_u64(), "{id}");
            assert_eq!(ours.sample as u64, theirs["sample"].as_u64().unwrap(), "{id}");
            assert_eq!(ours.verdict, theirs["verdict"], "{id}");
            assert_eq!(ours.goal, theirs["goal"], "{id}");
            for (points, key) in [(&ours.strengths, "strengths"), (&ours.focus, "focus")] {
                let theirs = theirs[key].as_array().unwrap();
                assert_eq!(points.len(), theirs.len(), "{id} {key}");
                for (point, their) in points.iter().zip(theirs) {
                    assert_eq!(point.label, their["label"], "{id}");
                    assert_eq!(point.note, their["note"], "{id}");
                    assert!((point.delta - their["delta"].as_f64().unwrap()).abs() < 1e-9, "{id}");
                }
            }
            for (context, key) in [(&ours.on_agent, "agentContext"), (&ours.on_map, "mapContext")] {
                assert_eq!(context.as_ref().map(|c| c.games as u64), theirs[key]["games"].as_u64(), "{id} {key}");
                if let Some(context) = context {
                    assert!((context.win_rate - theirs[key]["winRate"].as_f64().unwrap()).abs() < 1e-9, "{id}");
                    assert!((context.score - theirs[key]["score"].as_f64().unwrap()).abs() < 1e-9, "{id}");
                }
            }
        }
        assert_eq!(review(&games, "missing"), None);
    }
}
