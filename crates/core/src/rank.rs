//! Places ranks on one continuous ladder so they can be charted.

use crate::model::RankRef;

pub const TIERS: [&str; 9] =
    ["Iron", "Bronze", "Silver", "Gold", "Platinum", "Diamond", "Ascendant", "Immortal", "Radiant"];

/// Ladder points per tier: three divisions of 100 RR.
pub const TIER_POINTS: f64 = 300.0;

/// Tier and division, read once: the division may also arrive inside the tier,
/// as in "Diamond 2".
fn parts(rank: &RankRef) -> (&str, u32) {
    let tier = rank.tier.trim();
    match tier.rsplit_once(' ') {
        Some((name, number)) => match number.parse() {
            Ok(division) => (name.trim_end(), division),
            Err(_) => (tier, rank.division),
        },
        None => (tier, rank.division),
    }
}

/// Position on the ladder, or `None` for a tier this client does not know.
/// Without RR it is where the division begins.
///
/// ```
/// use aventas_core::{model::RankRef, rank::ladder};
/// let d2 = RankRef { tier: "Diamond".into(), division: 2, rr: Some(74) };
/// assert_eq!(ladder(&d2), Some(1674.0));
/// ```
pub fn ladder(rank: &RankRef) -> Option<f64> {
    let (name, division) = parts(rank);
    let tier = TIERS.iter().position(|t| t.eq_ignore_ascii_case(name))?;
    let division = if name.eq_ignore_ascii_case("Radiant") { 0 } else { division.clamp(1, 3) - 1 };
    // Immortal and Radiant RR runs past 100; clamp so tiers never overlap.
    Some(tier as f64 * TIER_POINTS + f64::from(division) * 100.0 + f64::from(rank.rr.unwrap_or(0).clamp(0, 100)))
}

/// The division that starts at `points`, the reverse of [`ladder`].
pub fn at(points: f64) -> RankRef {
    let step = (points.max(0.0) / 100.0) as usize;
    let tier = (step / 3).min(TIERS.len() - 1);
    RankRef { tier: TIERS[tier].into(), division: (step % 3) as u32 + 1, rr: None }
}

/// The rank as players write it. Radiant and Unranked have no division.
pub fn label(rank: &RankRef) -> String {
    let (tier, division) = parts(rank);
    if tier.is_empty() {
        "Unranked".into()
    } else if tier.eq_ignore_ascii_case("Radiant") || tier.eq_ignore_ascii_case("Unranked") {
        tier.into()
    } else {
        format!("{tier} {division}")
    }
}

/// The rank with its RR, where that is known: "Diamond 2, 74 RR".
pub fn standing(rank: &RankRef) -> String {
    match rank.rr {
        Some(rr) => format!("{}, {rr} RR", label(rank)),
        None => label(rank),
    }
}

/// The next division and the RR still needed for it. From Immortal up,
/// promotion depends on the leaderboard, so there is no fixed distance.
pub fn next(rank: &RankRef) -> Option<(String, i32)> {
    let rr = rank.rr?;
    let (name, division) = parts(rank);
    let tier = TIERS.iter().position(|t| t.eq_ignore_ascii_case(name))?;
    if tier >= 7 {
        return None;
    }
    let (tier, division) = if division < 3 { (tier, division + 1) } else { (tier + 1, 1) };
    let next = RankRef { tier: TIERS[tier].into(), division, rr: None };
    Some((label(&next), (100 - rr).clamp(0, 100)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rank(tier: &str, division: u32, rr: i32) -> RankRef {
        RankRef { tier: tier.into(), division, rr: Some(rr) }
    }

    #[test]
    fn ladder_is_monotonic_across_boundaries() {
        let climb = [
            rank("Iron", 1, 0),
            rank("Iron", 3, 99),
            rank("Bronze", 1, 0),
            rank("Ascendant", 3, 90),
            rank("Immortal", 1, 5),
            rank("Immortal", 3, 420),
            rank("Radiant", 1, 600),
        ];
        let points: Vec<_> = climb.iter().map(|r| ladder(r).unwrap()).collect();
        assert!(points.windows(2).all(|w| w[0] < w[1]), "{points:?}");
        assert_eq!(ladder(&rank("Unranked", 1, 0)), None);
        assert_eq!(label(&rank("Radiant", 1, 600)), "Radiant");
    }

    #[test]
    fn a_division_is_named_once_and_only_where_there_is_one() {
        let named_twice = rank("Diamond 2", 1, 74);
        assert_eq!(label(&named_twice), "Diamond 2");
        assert_eq!(ladder(&named_twice), ladder(&rank("Diamond", 2, 74)));
        assert_eq!(next(&named_twice), Some(("Diamond 3".into(), 26)));
        assert_eq!(label(&rank("Unranked", 1, 0)), "Unranked");
        assert_eq!(label(&rank("", 1, 0)), "Unranked");
    }

    #[test]
    fn next_division_crosses_tiers_and_stops_at_immortal() {
        assert_eq!(next(&rank("Diamond", 2, 74)), Some(("Diamond 3".into(), 26)));
        assert_eq!(next(&rank("Ascendant", 3, 90)), Some(("Immortal 1".into(), 10)));
        assert_eq!(next(&rank("Immortal", 1, 5)), None);
        assert_eq!(next(&rank("Unranked", 1, 0)), None);
    }
}
