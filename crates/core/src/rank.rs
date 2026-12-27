//! Places ranks on one continuous ladder so they can be charted.

use crate::model::RankRef;

pub const TIERS: [&str; 9] =
    ["Iron", "Bronze", "Silver", "Gold", "Platinum", "Diamond", "Ascendant", "Immortal", "Radiant"];

/// Ladder points per tier: three divisions of 100 RR.
pub const TIER_POINTS: f64 = 300.0;

/// Position on the ladder, or `None` for a tier this client does not know.
///
/// ```
/// use aventas_core::{model::RankRef, rank::ladder};
/// let d2 = RankRef { tier: "Diamond".into(), division: 2, rr: 74 };
/// assert_eq!(ladder(&d2), Some(1674.0));
/// ```
pub fn ladder(rank: &RankRef) -> Option<f64> {
    let tier = TIERS.iter().position(|t| t.eq_ignore_ascii_case(&rank.tier))?;
    let division = if rank.tier.eq_ignore_ascii_case("Radiant") { 0 } else { rank.division.clamp(1, 3) - 1 };
    // Immortal and Radiant RR runs past 100; clamp so tiers never overlap.
    Some(tier as f64 * TIER_POINTS + f64::from(division) * 100.0 + f64::from(rank.rr.clamp(0, 100)))
}

/// The division that starts at `points`, the reverse of [`ladder`].
pub fn at(points: f64) -> RankRef {
    let step = (points.max(0.0) / 100.0) as usize;
    let tier = (step / 3).min(TIERS.len() - 1);
    RankRef { tier: TIERS[tier].into(), division: (step % 3) as u32 + 1, rr: 0 }
}

pub fn label(rank: &RankRef) -> String {
    if rank.tier.eq_ignore_ascii_case("Radiant") {
        rank.tier.clone()
    } else {
        format!("{} {}", rank.tier, rank.division)
    }
}

/// The next division and the RR still needed for it. From Immortal up,
/// promotion depends on the leaderboard, so there is no fixed distance.
pub fn next(rank: &RankRef) -> Option<(String, i32)> {
    let tier = TIERS.iter().position(|t| t.eq_ignore_ascii_case(&rank.tier))?;
    if tier >= 7 {
        return None;
    }
    let (tier, division) = if rank.division < 3 { (tier, rank.division + 1) } else { (tier + 1, 1) };
    let next = RankRef { tier: TIERS[tier].into(), division, rr: 0 };
    Some((label(&next), (100 - rank.rr).clamp(0, 100)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rank(tier: &str, division: u32, rr: i32) -> RankRef {
        RankRef { tier: tier.into(), division, rr }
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
    fn next_division_crosses_tiers_and_stops_at_immortal() {
        assert_eq!(next(&rank("Diamond", 2, 74)), Some(("Diamond 3".into(), 26)));
        assert_eq!(next(&rank("Ascendant", 3, 90)), Some(("Immortal 1".into(), 10)));
        assert_eq!(next(&rank("Immortal", 1, 5)), None);
        assert_eq!(next(&rank("Unranked", 1, 0)), None);
    }
}
