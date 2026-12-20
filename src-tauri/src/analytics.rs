use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardRowInput {
    #[serde(default)]
    pub rank: Option<String>,
    #[serde(default)]
    pub is_self: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchInput {
    #[serde(default)]
    pub result: String,
    #[serde(default)]
    pub map: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub kills: Option<f64>,
    #[serde(default)]
    pub deaths: Option<f64>,
    #[serde(default)]
    pub assists: Option<f64>,
    #[serde(default)]
    pub acs: Option<f64>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub headshot_percent: Option<f64>,
    #[serde(default)]
    pub bodyshot_percent: Option<f64>,
    #[serde(default)]
    pub legshot_percent: Option<f64>,
    #[serde(default)]
    pub rr_change: Option<f64>,
    #[serde(default)]
    pub act: Option<String>,
    #[serde(default)]
    pub rank: Option<String>,
    #[serde(default)]
    pub top_weapon: Option<String>,
    #[serde(default)]
    pub scoreboard: Option<Vec<ScoreboardRowInput>>,
    #[serde(default)]
    pub party_members: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchFilterInput {
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub map: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub trend_metric: Option<String>,
    #[serde(default)]
    pub max_trend_points: Option<usize>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MatchFilterChoices {
    pub agents: Vec<String>,
    pub maps: Vec<String>,
    pub modes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MatchStats {
    pub total_matches: usize,
    pub wins: usize,
    pub losses: usize,
    pub win_rate: Option<f64>,
    pub total_kills: f64,
    pub total_deaths: f64,
    pub total_assists: f64,
    pub overall_kd: Option<f64>,
    pub average_acs: Option<f64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HitDistribution {
    pub headshot_percent: Option<f64>,
    pub bodyshot_percent: Option<f64>,
    pub legshot_percent: Option<f64>,
    pub sample_count: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentBreakdown {
    pub agent: String,
    pub matches: usize,
    pub wins: usize,
    pub losses: usize,
    pub win_rate: Option<f64>,
    pub kd: Option<f64>,
    pub average_acs: Option<f64>,
    pub average_hs: Option<f64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MapBreakdown {
    pub map: String,
    pub matches: usize,
    pub wins: usize,
    pub losses: usize,
    pub win_rate: Option<f64>,
    pub kd: Option<f64>,
    pub average_acs: Option<f64>,
    pub net_rr: Option<f64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WeaponBreakdown {
    pub weapon: String,
    pub matches: usize,
    pub wins: usize,
    pub win_rate: Option<f64>,
    pub share_percent: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TrendPoint {
    pub label: String,
    pub value: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActRankEntry {
    pub act: String,
    pub peak_tier: String,
    pub end_tier: String,
    pub wins: usize,
    pub net_rr: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DuoSynergyEntry {
    pub teammate: String,
    pub matches: usize,
    pub wins: usize,
    pub win_rate: f64,
    pub kd: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MatchStatsBundle {
    pub choices: MatchFilterChoices,
    pub filtered_count: usize,
    pub stats: MatchStats,
    pub hit_dist: HitDistribution,
    pub agent_breakdown: Vec<AgentBreakdown>,
    pub map_breakdown: Vec<MapBreakdown>,
    pub weapon_breakdown: Vec<WeaponBreakdown>,
    pub trend: Vec<TrendPoint>,
    pub act_history: Vec<ActRankEntry>,
    pub duo_synergy: Vec<DuoSynergyEntry>,
}

#[inline]
fn finite_opt(v: Option<f64>) -> Option<f64> {
    v.filter(|n| n.is_finite())
}

#[inline]
fn finite_or_zero(v: Option<f64>) -> f64 {
    finite_opt(v).unwrap_or(0.0)
}

#[inline]
fn safe_div(num: f64, den: f64) -> Option<f64> {
    if den > 0.0 && num.is_finite() && den.is_finite() {
        let res = num / den;
        if res.is_finite() {
            return Some(res);
        }
    }
    None
}

#[inline]
fn round_to(val: f64, decimals: i32) -> f64 {
    if !val.is_finite() {
        return 0.0;
    }
    let factor = 10_f64.powi(decimals);
    let rounded = (val * factor).round() / factor;
    if rounded.is_finite() {
        rounded
    } else {
        0.0
    }
}

fn get_filter_choices(matches: &[MatchInput]) -> MatchFilterChoices {
    let mut agents = BTreeSet::new();
    let mut maps = BTreeSet::new();
    let mut modes = BTreeSet::new();

    for m in matches {
        if let Some(ref a) = m.agent {
            if !a.is_empty() {
                agents.insert(a.clone());
            }
        }
        if !m.map.is_empty() {
            maps.insert(m.map.clone());
        }
        if let Some(ref mode) = m.mode {
            if !mode.is_empty() {
                modes.insert(mode.clone());
            }
        }
    }

    MatchFilterChoices {
        agents: agents.into_iter().collect(),
        maps: maps.into_iter().collect(),
        modes: modes.into_iter().collect(),
    }
}

fn filter_matches<'a>(
    matches: &'a [MatchInput],
    filter: &MatchFilterInput,
) -> Vec<&'a MatchInput> {
    let result_filter = filter.result.as_deref().unwrap_or("all");
    let agent_filter = filter
        .agent
        .as_deref()
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_lowercase);
    let map_filter = filter
        .map
        .as_deref()
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_lowercase);
    let mode_filter = filter
        .mode
        .as_deref()
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_lowercase);

    matches
        .iter()
        .filter(|m| {
            if result_filter == "wins" && m.result != "victory" {
                return false;
            }
            if result_filter == "losses" && m.result != "defeat" {
                return false;
            }
            if let Some(ref af) = agent_filter {
                let ma = m.agent.as_deref().unwrap_or("").to_lowercase();
                if ma != *af {
                    return false;
                }
            }
            if let Some(ref mf) = map_filter {
                if m.map.to_lowercase() != *mf {
                    return false;
                }
            }
            if let Some(ref mdf) = mode_filter {
                let mm = m.mode.as_deref().unwrap_or("").to_lowercase();
                if mm != *mdf {
                    return false;
                }
            }
            true
        })
        .collect()
}

fn compute_stats(matches: &[&MatchInput]) -> MatchStats {
    let total_matches = matches.len();
    if total_matches == 0 {
        return MatchStats {
            total_matches: 0,
            wins: 0,
            losses: 0,
            win_rate: None,
            total_kills: 0.0,
            total_deaths: 0.0,
            total_assists: 0.0,
            overall_kd: None,
            average_acs: None,
        };
    }

    let mut wins = 0usize;
    let mut losses = 0usize;
    let mut total_kills = 0.0_f64;
    let mut total_deaths = 0.0_f64;
    let mut total_assists = 0.0_f64;
    let mut acs_sum = 0.0_f64;
    let mut acs_count = 0usize;

    for m in matches {
        if m.result == "victory" {
            wins += 1;
        } else {
            losses += 1;
        }
        total_kills += finite_or_zero(m.kills);
        total_deaths += finite_or_zero(m.deaths);
        total_assists += finite_or_zero(m.assists);
        if let Some(acs) = finite_opt(m.acs) {
            acs_sum += acs;
            acs_count += 1;
        }
    }

    let win_rate = safe_div((wins as f64) * 100.0, total_matches as f64);
    let overall_kd = safe_div(total_kills, total_deaths);
    let average_acs = safe_div(acs_sum, acs_count as f64);

    MatchStats {
        total_matches,
        wins,
        losses,
        win_rate,
        total_kills: if total_kills.is_finite() {
            total_kills
        } else {
            0.0
        },
        total_deaths: if total_deaths.is_finite() {
            total_deaths
        } else {
            0.0
        },
        total_assists: if total_assists.is_finite() {
            total_assists
        } else {
            0.0
        },
        overall_kd,
        average_acs,
    }
}

fn compute_hit_dist(matches: &[&MatchInput]) -> HitDistribution {
    let mut hs_sum = 0.0_f64;
    let mut hs_count = 0usize;
    let mut bs_sum = 0.0_f64;
    let mut bs_count = 0usize;
    let mut ls_sum = 0.0_f64;
    let mut ls_count = 0usize;

    for m in matches {
        if let Some(v) = finite_opt(m.headshot_percent) {
            hs_sum += v;
            hs_count += 1;
        }
        if let Some(v) = finite_opt(m.bodyshot_percent) {
            bs_sum += v;
            bs_count += 1;
        }
        if let Some(v) = finite_opt(m.legshot_percent) {
            ls_sum += v;
            ls_count += 1;
        }
    }

    HitDistribution {
        headshot_percent: safe_div(hs_sum, hs_count as f64),
        bodyshot_percent: safe_div(bs_sum, bs_count as f64),
        legshot_percent: safe_div(ls_sum, ls_count as f64),
        sample_count: hs_count.max(bs_count).max(ls_count),
    }
}

fn compute_agent_breakdown(matches: &[&MatchInput]) -> Vec<AgentBreakdown> {
    let mut by_agent: HashMap<String, Vec<&MatchInput>> = HashMap::new();
    for &m in matches {
        let key = m
            .agent
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Unknown")
            .to_string();
        by_agent.entry(key).or_default().push(m);
    }

    let mut rows: Vec<AgentBreakdown> = by_agent
        .into_iter()
        .map(|(agent, group)| {
            let stats = compute_stats(&group);
            let hits = compute_hit_dist(&group);
            AgentBreakdown {
                agent,
                matches: stats.total_matches,
                wins: stats.wins,
                losses: stats.losses,
                win_rate: stats.win_rate,
                kd: stats.overall_kd,
                average_acs: stats.average_acs,
                average_hs: hits.headshot_percent,
            }
        })
        .collect();

    rows.sort_by(|a, b| {
        b.matches
            .cmp(&a.matches)
            .then_with(|| {
                let b_wr = b.win_rate.unwrap_or(-1.0);
                let a_wr = a.win_rate.unwrap_or(-1.0);
                b_wr.total_cmp(&a_wr)
            })
            .then_with(|| a.agent.cmp(&b.agent))
    });
    rows
}

fn compute_map_breakdown(matches: &[&MatchInput]) -> Vec<MapBreakdown> {
    let mut by_map: HashMap<String, Vec<&MatchInput>> = HashMap::new();
    for &m in matches {
        let trimmed = m.map.trim();
        let key = if trimmed.is_empty() {
            "Unknown".to_string()
        } else {
            trimmed.to_string()
        };
        by_map.entry(key).or_default().push(m);
    }

    let mut rows: Vec<MapBreakdown> = by_map
        .into_iter()
        .map(|(map, group)| {
            let stats = compute_stats(&group);
            let mut rr_sum = 0.0_f64;
            let mut rr_count = 0usize;
            for m in &group {
                if let Some(rr) = finite_opt(m.rr_change) {
                    rr_sum += rr;
                    rr_count += 1;
                }
            }
            MapBreakdown {
                map,
                matches: stats.total_matches,
                wins: stats.wins,
                losses: stats.losses,
                win_rate: stats.win_rate,
                kd: stats.overall_kd,
                average_acs: stats.average_acs,
                net_rr: if rr_count > 0 && rr_sum.is_finite() {
                    Some(rr_sum)
                } else {
                    None
                },
            }
        })
        .collect();

    rows.sort_by(|a, b| {
        b.matches
            .cmp(&a.matches)
            .then_with(|| {
                let b_wr = b.win_rate.unwrap_or(-1.0);
                let a_wr = a.win_rate.unwrap_or(-1.0);
                b_wr.total_cmp(&a_wr)
            })
            .then_with(|| a.map.cmp(&b.map))
    });
    rows
}

fn compute_weapon_breakdown(matches: &[&MatchInput]) -> Vec<WeaponBreakdown> {
    struct WeaponAgg {
        matches: usize,
        wins: usize,
    }
    let mut counts: HashMap<String, WeaponAgg> = HashMap::new();
    let mut total_with_weapon = 0usize;

    for m in matches {
        let Some(weapon) = m
            .top_weapon
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        total_with_weapon += 1;
        let entry = counts
            .entry(weapon.to_string())
            .or_insert(WeaponAgg { matches: 0, wins: 0 });
        entry.matches += 1;
        if m.result == "victory" {
            entry.wins += 1;
        }
    }

    if total_with_weapon == 0 {
        return Vec::new();
    }

    let mut rows: Vec<WeaponBreakdown> = counts
        .into_iter()
        .map(|(weapon, entry)| WeaponBreakdown {
            weapon,
            matches: entry.matches,
            wins: entry.wins,
            win_rate: safe_div((entry.wins as f64) * 100.0, entry.matches as f64),
            share_percent: safe_div((entry.matches as f64) * 100.0, total_with_weapon as f64)
                .unwrap_or(0.0),
        })
        .collect();

    rows.sort_by(|a, b| {
        b.matches
            .cmp(&a.matches)
            .then_with(|| b.wins.cmp(&a.wins))
            .then_with(|| a.weapon.cmp(&b.weapon))
    });
    rows
}

// Howard Hinnant's civil-from-days / days-from-civil algorithms (UTC).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m_adj = if m > 2 { m - 3 } else { m + 9 } as u64;
    let doy = (153 * m_adj + 2) / 5 + (d as u64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + (doe as i64) - 719468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

/// Parses an ISO-8601 date string into `(epoch_millis, utc_year, utc_month_1_to_12)`.
fn parse_iso_date(raw: &str) -> Option<(i64, i64, u32)> {
    let s = raw.trim();
    if s.len() < 10 {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes.get(4) != Some(&b'-') || bytes.get(7) != Some(&b'-') {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    let mut hour: i64 = 0;
    let mut minute: i64 = 0;
    let mut second: i64 = 0;
    let mut millis: i64 = 0;
    let mut tz_offset_secs: i64 = 0;

    if s.len() > 10 {
        let sep = *bytes.get(10)?;
        if sep != b'T' && sep != b't' && sep != b' ' {
            return None;
        }
        let rest = s.get(11..)?;
        if rest.len() < 8 {
            return None;
        }
        let rb = rest.as_bytes();
        if rb.get(2) != Some(&b':') || rb.get(5) != Some(&b':') {
            return None;
        }
        hour = rest.get(0..2)?.parse().ok()?;
        minute = rest.get(3..5)?.parse().ok()?;
        second = rest.get(6..8)?.parse().ok()?;
        if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) || !(0..=60).contains(&second) {
            return None;
        }

        let mut tail = rest.get(8..).unwrap_or("");
        if let Some(after_dot) = tail.strip_prefix('.') {
            let digits_len = after_dot
                .bytes()
                .take_while(|b| b.is_ascii_digit())
                .count();
            let frac_str = &after_dot[..digits_len];
            let mut ms_val: i64 = 0;
            for (idx, b) in frac_str.bytes().take(3).enumerate() {
                let d = (b - b'0') as i64;
                ms_val += match idx {
                    0 => d * 100,
                    1 => d * 10,
                    _ => d,
                };
            }
            millis = ms_val;
            tail = &after_dot[digits_len..];
        }

        if !tail.is_empty() && tail != "Z" && tail != "z" {
            let sign: i64 = if let Some(t) = tail.strip_prefix('+') {
                tail = t;
                1
            } else {
                let t = tail.strip_prefix('-')?;
                tail = t;
                -1
            };
            let tz_h: i64 = tail.get(0..2)?.parse().ok()?;
            let tz_m: i64 = if tail.len() >= 5 && tail.as_bytes().get(2) == Some(&b':') {
                tail.get(3..5)?.parse().ok()?
            } else if tail.len() >= 4 {
                tail.get(2..4)?.parse().ok()?
            } else {
                0
            };
            tz_offset_secs = sign * (tz_h * 3600 + tz_m * 60);
        }
    }

    let days = days_from_civil(year, month, day);
    let secs = days * 86_400 + hour * 3_600 + minute * 60 + second - tz_offset_secs;
    let epoch_ms = secs * 1_000 + millis;
    let utc_days = secs.div_euclid(86_400);
    let (utc_year, utc_month, _) = civil_from_days(utc_days);
    Some((epoch_ms, utc_year, utc_month))
}

fn sort_oldest_first<'a>(matches: &[&'a MatchInput]) -> Vec<&'a MatchInput> {
    let mut keyed: Vec<(i64, usize, &'a MatchInput)> = matches
        .iter()
        .enumerate()
        .map(|(idx, &m)| {
            let ts = parse_iso_date(&m.date).map(|(ms, _, _)| ms).unwrap_or(0);
            (ts, idx, m)
        })
        .collect();
    keyed.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    keyed.into_iter().map(|(_, _, m)| m).collect()
}

fn build_metric_trend_series(
    matches: &[&MatchInput],
    metric: &str,
    max_points: usize,
) -> Vec<TrendPoint> {
    if max_points == 0 {
        return Vec::new();
    }
    let sorted = sort_oldest_first(matches);
    let mut points: Vec<TrendPoint> = Vec::new();

    for m in sorted {
        let value = match metric {
            "acs" => finite_opt(m.acs),
            "kd" => match (finite_opt(m.kills), finite_opt(m.deaths)) {
                (Some(k), Some(d)) => {
                    if d > 0.0 {
                        Some(round_to(k / d, 2))
                    } else {
                        Some(k)
                    }
                }
                _ => None,
            },
            "rr" => finite_opt(m.rr_change),
            _ => finite_opt(m.acs),
        };

        let Some(v) = value.filter(|n| n.is_finite()) else {
            continue;
        };

        points.push(TrendPoint {
            label: format!("{} #{}", m.map, points.len() + 1),
            value: v,
            result: if m.result.is_empty() {
                None
            } else {
                Some(m.result.clone())
            },
            map: if m.map.is_empty() {
                None
            } else {
                Some(m.map.clone())
            },
            agent: m.agent.clone(),
        });
    }

    if points.len() > max_points {
        points.drain(0..points.len() - max_points);
    }
    points
}

const TIER_ORDER: [&str; 9] = [
    "Iron",
    "Bronze",
    "Silver",
    "Gold",
    "Platinum",
    "Diamond",
    "Ascendant",
    "Immortal",
    "Radiant",
];

fn parse_rank_score(raw: Option<&str>) -> Option<(String, i32)> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }

    let lower = trimmed.to_lowercase();
    let mut matched_tier_idx: Option<usize> = None;
    let mut remainder = "";

    for (idx, tier) in TIER_ORDER.iter().enumerate() {
        let tier_lower = tier.to_lowercase();
        if let Some(rest) = lower.strip_prefix(&tier_lower) {
            matched_tier_idx = Some(idx);
            remainder = rest.trim();
            break;
        }
    }

    let tier_idx = matched_tier_idx?;
    let canonical = TIER_ORDER[tier_idx];

    if canonical == "Radiant" {
        if remainder.is_empty() {
            return Some(("Radiant".to_string(), (tier_idx as i32) * 3 + 3));
        }
        if matches!(remainder, "1" | "2" | "3") {
            return Some(("Radiant".to_string(), (tier_idx as i32) * 3 + 3));
        }
        return None;
    }

    let div: i32 = if remainder.is_empty() {
        1
    } else if remainder.len() == 1 {
        let c = remainder.as_bytes()[0];
        if (b'1'..=b'3').contains(&c) {
            (c - b'0') as i32
        } else {
            return None;
        }
    } else {
        return None;
    };

    Some((
        format!("{canonical} {div}"),
        (tier_idx as i32) * 3 + div,
    ))
}

fn infer_act_label(m: &MatchInput) -> String {
    if let Some(ref act) = m.act {
        let trimmed = act.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Some((_, year, month)) = parse_iso_date(&m.date) {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        if let Some(mon_str) = MONTHS.get((month.saturating_sub(1)) as usize) {
            return format!("{mon_str} {year}");
        }
    }
    "Unknown Act".to_string()
}

fn extract_match_rank(m: &MatchInput) -> Option<&str> {
    if let Some(ref r) = m.rank {
        let trimmed = r.trim();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    if let Some(ref sb) = m.scoreboard {
        for row in sb {
            if row.is_self.unwrap_or(false) {
                if let Some(ref r) = row.rank {
                    let trimmed = r.trim();
                    if !trimmed.is_empty() {
                        return Some(trimmed);
                    }
                }
            }
        }
    }
    None
}

fn build_act_rank_history(matches: &[&MatchInput]) -> Vec<ActRankEntry> {
    if matches.is_empty() {
        return Vec::new();
    }

    let sorted = sort_oldest_first(matches);
    struct ActGroup {
        act: String,
        wins: usize,
        net_rr: f64,
        peak_score: i32,
        peak_tier: String,
        end_tier: String,
    }

    let mut groups: Vec<ActGroup> = Vec::new();
    let mut index_by_act: HashMap<String, usize> = HashMap::new();

    for m in sorted {
        let act = infer_act_label(m);
        let idx = if let Some(&existing) = index_by_act.get(&act) {
            existing
        } else {
            let new_idx = groups.len();
            groups.push(ActGroup {
                act: act.clone(),
                wins: 0,
                net_rr: 0.0,
                peak_score: -1,
                peak_tier: "Unranked".to_string(),
                end_tier: "Unranked".to_string(),
            });
            index_by_act.insert(act, new_idx);
            new_idx
        };

        let group = &mut groups[idx];
        if m.result == "victory" {
            group.wins += 1;
        }
        if let Some(rr) = finite_opt(m.rr_change) {
            let next_rr = group.net_rr + rr;
            if next_rr.is_finite() {
                group.net_rr = next_rr;
            }
        }
        if let Some((label, score)) = parse_rank_score(extract_match_rank(m)) {
            if score > group.peak_score {
                group.peak_score = score;
                group.peak_tier = label.clone();
            }
            group.end_tier = label;
        }
    }

    groups
        .into_iter()
        .map(|g| ActRankEntry {
            act: g.act,
            peak_tier: g.peak_tier,
            end_tier: g.end_tier,
            wins: g.wins,
            net_rr: if g.net_rr.is_finite() { g.net_rr } else { 0.0 },
        })
        .collect()
}

fn compute_duo_synergy(matches: &[&MatchInput]) -> Vec<DuoSynergyEntry> {
    struct DuoAgg {
        teammate: String,
        matches: usize,
        wins: usize,
        kills: f64,
        deaths: f64,
    }

    let mut buckets: HashMap<String, DuoAgg> = HashMap::new();

    for m in matches {
        let Some(ref members) = m.party_members else {
            continue;
        };
        if members.is_empty() {
            continue;
        }
        let mut seen_in_match: HashSet<String> = HashSet::new();
        let kills = finite_or_zero(m.kills);
        let deaths = finite_or_zero(m.deaths);
        let is_win = m.result == "victory";

        for raw_name in members {
            let teammate = raw_name.trim();
            if teammate.is_empty() {
                continue;
            }
            let key = teammate.to_lowercase();
            if !seen_in_match.insert(key.clone()) {
                continue;
            }
            let entry = buckets.entry(key).or_insert_with(|| DuoAgg {
                teammate: teammate.to_string(),
                matches: 0,
                wins: 0,
                kills: 0.0,
                deaths: 0.0,
            });
            entry.matches += 1;
            if is_win {
                entry.wins += 1;
            }
            entry.kills += kills;
            entry.deaths += deaths;
        }
    }

    let mut rows: Vec<DuoSynergyEntry> = buckets
        .into_values()
        .map(|entry| {
            let raw_win_rate = safe_div((entry.wins as f64) * 100.0, entry.matches as f64)
                .unwrap_or(0.0);
            let win_rate = round_to(raw_win_rate, 1);
            let raw_kd = if entry.deaths > 0.0 {
                safe_div(entry.kills, entry.deaths).unwrap_or(0.0)
            } else {
                entry.kills
            };
            let kd = round_to(raw_kd, 2);

            DuoSynergyEntry {
                teammate: entry.teammate,
                matches: entry.matches,
                wins: entry.wins,
                win_rate,
                kd,
            }
        })
        .collect();

    rows.sort_by(|a, b| {
        b.matches
            .cmp(&a.matches)
            .then_with(|| b.win_rate.total_cmp(&a.win_rate))
            .then_with(|| a.teammate.cmp(&b.teammate))
    });
    rows
}

#[tauri::command]
pub fn compute_match_stats_bundle(
    matches: Vec<MatchInput>,
    filter: Option<MatchFilterInput>,
) -> MatchStatsBundle {
    let filter = filter.unwrap_or_default();
    let choices = get_filter_choices(&matches);
    let filtered = filter_matches(&matches, &filter);
    let metric = filter.trend_metric.as_deref().unwrap_or("acs");
    let max_points = filter.max_trend_points.unwrap_or(10);

    let stats = compute_stats(&filtered);
    let hit_dist = compute_hit_dist(&filtered);
    let agent_breakdown = compute_agent_breakdown(&filtered);
    let map_breakdown = compute_map_breakdown(&filtered);
    let weapon_breakdown = compute_weapon_breakdown(&filtered);
    let trend = build_metric_trend_series(&filtered, metric, max_points);
    let act_history = build_act_rank_history(&filtered);
    let duo_synergy = compute_duo_synergy(&filtered);

    MatchStatsBundle {
        choices,
        filtered_count: filtered.len(),
        stats,
        hit_dist,
        agent_breakdown,
        map_breakdown,
        weapon_breakdown,
        trend,
        act_history,
        duo_synergy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_match(
        result: &str,
        map: &str,
        agent: &str,
        date: &str,
        kills: f64,
        deaths: f64,
        assists: f64,
    ) -> MatchInput {
        MatchInput {
            result: result.to_string(),
            map: map.to_string(),
            date: date.to_string(),
            kills: Some(kills),
            deaths: Some(deaths),
            assists: Some(assists),
            acs: Some(250.0),
            agent: Some(agent.to_string()),
            mode: Some("Competitive".to_string()),
            headshot_percent: Some(25.0),
            bodyshot_percent: Some(65.0),
            legshot_percent: Some(10.0),
            rr_change: Some(20.0),
            act: Some("V26 A1".to_string()),
            rank: Some("Ascendant 1".to_string()),
            top_weapon: Some("Vandal".to_string()),
            scoreboard: None,
            party_members: Some(vec!["Duo#NA1".to_string()]),
        }
    }

    #[test]
    fn empty_matches_returns_null_safe_bundle() {
        let bundle = compute_match_stats_bundle(vec![], None);
        assert_eq!(bundle.filtered_count, 0);
        assert_eq!(bundle.stats.total_matches, 0);
        assert_eq!(bundle.stats.win_rate, None);
        assert_eq!(bundle.stats.overall_kd, None);
        assert_eq!(bundle.stats.average_acs, None);
        assert_eq!(bundle.hit_dist.sample_count, 0);
        assert!(bundle.agent_breakdown.is_empty());
        assert!(bundle.map_breakdown.is_empty());
        assert!(bundle.weapon_breakdown.is_empty());
        assert!(bundle.trend.is_empty());
        assert!(bundle.act_history.is_empty());
        assert!(bundle.duo_synergy.is_empty());
    }

    #[test]
    fn non_finite_inputs_are_ignored_safely() {
        let mut m = sample_match("victory", "Ascent", "Jett", "2026-05-01T12:00:00Z", 20.0, 0.0, 5.0);
        m.kills = Some(f64::NAN);
        m.acs = Some(f64::INFINITY);
        m.headshot_percent = Some(f64::NEG_INFINITY);
        m.rr_change = Some(f64::NAN);

        let bundle = compute_match_stats_bundle(vec![m], None);
        assert_eq!(bundle.stats.total_matches, 1);
        assert_eq!(bundle.stats.total_kills, 0.0);
        assert_eq!(bundle.stats.overall_kd, None);
        assert_eq!(bundle.stats.average_acs, None);
        assert_eq!(bundle.hit_dist.headshot_percent, None);
        assert_eq!(bundle.act_history[0].net_rr, 0.0);
    }

    #[test]
    fn filters_and_breakdowns_match_expected_values() {
        let m1 = sample_match("victory", "Ascent", "Jett", "2026-05-01T12:00:00Z", 24.0, 12.0, 4.0);
        let mut m2 = sample_match("defeat", "Bind", "Omen", "2026-05-02T12:00:00Z", 15.0, 15.0, 8.0);
        m2.acs = Some(190.0);
        m2.rr_change = Some(-16.0);
        m2.rank = Some("Ascendant 2".to_string());
        m2.top_weapon = Some("Phantom".to_string());
        m2.party_members = Some(vec!["Duo#NA1".to_string(), "duo#na1".to_string()]);

        let bundle = compute_match_stats_bundle(
            vec![m2.clone(), m1.clone()],
            Some(MatchFilterInput {
                agent: Some("Jett".to_string()),
                trend_metric: Some("kd".to_string()),
                ..Default::default()
            }),
        );

        assert_eq!(bundle.choices.agents, vec!["Jett", "Omen"]);
        assert_eq!(bundle.choices.maps, vec!["Ascent", "Bind"]);
        assert_eq!(bundle.filtered_count, 1);
        assert_eq!(bundle.stats.wins, 1);
        assert_eq!(bundle.stats.overall_kd, Some(2.0));
        assert_eq!(bundle.trend.len(), 1);
        assert_eq!(bundle.trend[0].value, 2.0);
        assert_eq!(bundle.duo_synergy.len(), 1);
        assert_eq!(bundle.duo_synergy[0].matches, 1);
        assert_eq!(bundle.duo_synergy[0].win_rate, 100.0);

        let full = compute_match_stats_bundle(vec![m2, m1], None);
        assert_eq!(full.filtered_count, 2);
        assert_eq!(full.act_history.len(), 1);
        assert_eq!(full.act_history[0].peak_tier, "Ascendant 2");
        assert_eq!(full.act_history[0].end_tier, "Ascendant 2");
        assert_eq!(full.act_history[0].net_rr, 4.0);
        assert_eq!(full.duo_synergy[0].matches, 2);
    }

    #[test]
    fn iso_date_inferred_act_and_rank_parsing() {
        let mut m = sample_match("victory", "Haven", "Sova", "2026-12-18T19:00:00Z", 10.0, 5.0, 5.0);
        m.act = None;
        m.rank = Some("Radiant".to_string());
        let bundle = compute_match_stats_bundle(vec![m], None);
        assert_eq!(bundle.act_history[0].act, "Dec 2026");
        assert_eq!(bundle.act_history[0].peak_tier, "Radiant");
    }
}
