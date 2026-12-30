//! Wire types for `/api/companion/*`, mirroring `src/companion/data/types.ts`
//! in the website repository. `tests` decode real handler output against them.

use serde::{Deserialize, Deserializer, Serialize};

/// The API sends `null` where a rollup is undefined; read it as the default.
fn nullable<'de, D: Deserializer<'de>, T: Default + Deserialize<'de>>(d: D) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RankRef {
    pub tier: String,
    pub division: u32,
    /// Riot's match data has ranks without it.
    pub rr: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub riot_id: String,
    pub tagline: String,
    pub region: String,
    pub account_level: u32,
    pub current_rank: RankRef,
    pub peak_rank: RankRef,
    pub last_updated: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileMeta {
    pub has_riot_link: bool,
    pub is_demo: bool,
    pub is_public: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Profile {
    pub player: Player,
    pub meta: ProfileMeta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchResult {
    Victory,
    Defeat,
    /// Anything newer than this client understands, e.g. a draw.
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub id: String,
    pub map: String,
    pub agent: String,
    pub mode: String,
    pub result: MatchResult,
    pub rounds_won: u32,
    pub rounds_lost: u32,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub acs: f64,
    pub adr: f64,
    pub headshot_percent: f64,
    /// Unix milliseconds.
    pub played_at: i64,
    #[serde(default)]
    pub rr_change: Option<i32>,
}

impl Match {
    pub fn competitive(&self) -> bool {
        self.mode == "competitive"
    }

    pub fn kd(&self) -> f64 {
        f64::from(self.kills) / f64::from(self.deaths.max(1))
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Deltas {
    #[serde(deserialize_with = "nullable")]
    pub win_rate_pts: f64,
    #[serde(deserialize_with = "nullable")]
    pub kd: f64,
    #[serde(deserialize_with = "nullable")]
    pub acs_pct: f64,
    #[serde(deserialize_with = "nullable")]
    pub adr_pct: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Statistics {
    pub win_rate: f64,
    pub kd: f64,
    pub acs: f64,
    pub adr: f64,
    pub headshot_percent: f64,
    pub games: u32,
    #[serde(default)]
    pub deltas: Deltas,
}

/// One row of the agents or maps table. The two endpoints differ only in the
/// name of the key column and which comparison fields they send.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Breakdown {
    #[serde(alias = "agent", alias = "map")]
    pub name: String,
    pub games: u32,
    pub wins: u32,
    pub losses: u32,
    pub win_rate: f64,
    pub kd: f64,
    pub acs: f64,
    pub adr: f64,
    pub headshot_percent: f64,
    #[serde(default)]
    pub pick_rate: Option<f64>,
    #[serde(default)]
    pub recent_games: u32,
    #[serde(default)]
    pub recent_win_rate: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Insight {
    pub id: String,
    #[serde(default)]
    pub category: String,
    pub title: String,
    pub body: String,
    pub stat: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub player: Player,
    pub statistics: Statistics,
    pub recent_matches: Vec<Match>,
    pub agents: Vec<Breakdown>,
    pub maps: Vec<Breakdown>,
    pub insights: Vec<Insight>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MatchPage {
    pub total: usize,
    pub offset: usize,
    pub matches: Vec<Match>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchComparison {
    pub recent_acs: f64,
    pub acs_delta_pct: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetail {
    #[serde(rename = "match")]
    pub game: Match,
    pub comparison: MatchComparison,
    pub rank_at_match: RankRef,
    #[serde(default)]
    pub rr_change: Option<i32>,
    /// Everyone in the match and its rounds, where Riot match data is connected.
    #[serde(default)]
    pub lobby: Option<crate::rounds::Lobby>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Agents {
    pub agents: Vec<Breakdown>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Maps {
    pub maps: Vec<Breakdown>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RankSnapshot {
    pub at: i64,
    #[serde(flatten)]
    pub rank: RankRef,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowSummary {
    pub games: u32,
    pub win_rate: f64,
    pub acs: f64,
    pub adr: f64,
    pub kd: f64,
    pub headshot_percent: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Comparison {
    pub current: WindowSummary,
    pub previous: WindowSummary,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub rank_history: Vec<RankSnapshot>,
    /// Competitive matches, newest first, capped at 50 by the API.
    pub series: Vec<Match>,
    pub comparison: Comparison,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalRecord {
    pub id: String,
    pub metric: String,
    pub value: f64,
    pub format: String,
    pub match_id: String,
    pub map: String,
    pub agent: String,
    pub played_at: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionBucket {
    pub slot: String,
    pub games: u32,
    pub win_rate: f64,
    pub kd: f64,
    pub acs: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Analytics {
    pub records: Vec<PersonalRecord>,
    pub sessions: Vec<SessionBucket>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Insights {
    pub insights: Vec<Insight>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicSummary {
    pub handle: String,
    pub riot_id: String,
    pub tagline: String,
    pub region: String,
    pub account_level: u32,
    pub current_rank: RankRef,
    pub peak_rank: RankRef,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlayerSearch {
    pub players: Vec<PublicSummary>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicProfile {
    #[serde(flatten)]
    pub summary: PublicSummary,
    /// `null` when the member is listed but has no matches yet.
    pub statistics: Option<Statistics>,
    pub top_agents: Vec<Breakdown>,
    pub top_maps: Vec<Breakdown>,
    /// Newest first.
    pub recent_form: Vec<MatchResult>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PublicPlayer {
    pub player: PublicProfile,
}

/// What a Pro member picked on the website. The site only stores these ids.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProPrefs {
    pub accent: Option<String>,
    pub title: Option<String>,
    pub showcase_badge: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct Pro {
    pub active: bool,
    /// Unix milliseconds.
    pub until: Option<i64>,
    pub prefs: ProPrefs,
}

impl ProPrefs {
    pub fn badge_name(&self) -> Option<&'static str> {
        Some(match self.showcase_badge.as_deref()? {
            "veteran" => "Veteran",
            "closer" => "Closer",
            "heater" => "Heater",
            "standout" => "Standout",
            "deadeye" => "Deadeye",
            "carry" => "Carry",
            "cartographer" => "Cartographer",
            "flex" => "Flex",
            "pool" => "Agent Pool",
            "otp" => "One-Trick",
            "ace" => "Ace Hunter",
            "regular" => "Regular",
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Period {
    Last10,
    Last20,
    Last50,
    #[default]
    All,
}

impl Period {
    pub const ALL: [Self; 4] = [Self::Last10, Self::Last20, Self::Last50, Self::All];

    pub fn query(self) -> &'static str {
        match self {
            Self::Last10 => "10",
            Self::Last20 => "20",
            Self::Last50 => "50",
            Self::All => "all",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Last10 => "Last 10",
            Self::Last20 => "Last 20",
            Self::Last50 => "Last 50",
            Self::All => "All matches",
        }
    }
}

/// Whether the member's Riot account is connected, and whether it can be yet.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RiotLink {
    pub available: bool,
    pub linked: bool,
    pub riot_id: Option<String>,
    pub tagline: Option<String>,
}

/// One helping of new matches from Riot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Fetched {
    pub added: u32,
    pub more: bool,
}

/// Averages over some ranked matches.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Averages {
    pub games: u32,
    pub wins: u32,
    pub losses: u32,
    #[serde(deserialize_with = "nullable")]
    pub kd: f64,
    #[serde(deserialize_with = "nullable")]
    pub acs: f64,
    #[serde(deserialize_with = "nullable")]
    pub adr: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreLine {
    pub agent: String,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub acs: f64,
}

/// A match two teammates won or lost together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedMatch {
    /// The member's own match.
    pub id: String,
    pub map: String,
    pub result: MatchResult,
    pub rounds_won: u32,
    pub rounds_lost: u32,
    pub played_at: i64,
    pub you: ScoreLine,
    pub them: ScoreLine,
}

/// A friend who agreed to share, with how the member does beside them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Teammate {
    pub id: String,
    pub name: String,
    pub tagline: Option<String>,
    pub since: i64,
    pub you: Averages,
    pub them: Averages,
    /// The member's other ranked matches.
    pub without: Averages,
    /// The latest matches together, newest first.
    pub matches: Vec<SharedMatch>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Teammates {
    pub teammates: Vec<Teammate>,
    /// Until when the last code still works, if nobody has used it.
    pub invite_expires_at: Option<i64>,
}

/// A code that makes whoever enters it a teammate, once.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Invite {
    pub code: String,
    pub expires_at: i64,
}
