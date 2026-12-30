//! Client for the Aventas Companion API.

use std::sync::Arc;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use thiserror::Error;

use crate::combat::Combat;
use crate::goals::Goal;
use crate::http::{MAX_JSON_BYTES, api_agent};
use crate::model::{
    Agents, Analytics, Dashboard, Fetched, Insights, Invite, Maps, MatchDetail, MatchPage, Period, PlayerSearch, Pro,
    Profile, Progress, PublicPlayer, RiotLink, Teammates,
};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ApiError {
    #[error("Your sign-in has expired. Sign in again to continue.")]
    Unauthorized,
    /// The site keeps every Companion route behind a 404 until launch.
    #[error("Companion isn't open yet. Your stats will appear here once it launches.")]
    NotLaunched,
    #[error("That page no longer exists.")]
    NotFound,
    #[error("Too many requests. Wait a minute, then try again.")]
    RateLimited,
    #[error("Can't reach Aventas. Check your internet connection, then try again.")]
    Offline,
    #[error("{0}")]
    Rejected(String),
    #[error("Aventas is having trouble right now. Try again in a few minutes.")]
    Server,
    #[error("Aventas sent something this version can't read. Check for an update in Settings.")]
    Incompatible,
}

pub struct Reply {
    pub status: u16,
    pub body: String,
}

/// How requests travel: the live site, or the bundled sample data.
pub trait Transport: Send + Sync {
    fn send(&self, path: &str, body: Option<&Value>) -> Result<Reply, ApiError>;
}

/// The live site, authenticated with a bearer session token when present.
pub struct Site {
    agent: ureq::Agent,
    base: String,
    token: Option<String>,
}

impl Site {
    pub fn new(base: impl Into<String>, token: Option<String>) -> Self {
        Self { agent: api_agent(), base: base.into(), token }
    }
}

impl Transport for Site {
    fn send(&self, path: &str, body: Option<&Value>) -> Result<Reply, ApiError> {
        let url = format!("{}{path}", self.base);
        let auth = self.token.as_ref().map(|t| format!("Bearer {t}"));
        let result = if let Some(body) = body {
            let mut request = self.agent.post(&url).header("Content-Type", "application/json");
            if let Some(auth) = &auth {
                request = request.header("Authorization", auth);
            }
            request.send(body.to_string())
        } else {
            let mut request = self.agent.get(&url).header("Accept", "application/json");
            if let Some(auth) = &auth {
                request = request.header("Authorization", auth);
            }
            request.call()
        };
        let mut response = result.map_err(|_| ApiError::Offline)?;
        let status = response.status().as_u16();
        let body =
            response.body_mut().with_config().limit(MAX_JSON_BYTES).read_to_string().map_err(|_| ApiError::Offline)?;
        Ok(Reply { status, body })
    }
}

#[derive(Deserialize)]
struct Goals {
    goals: Vec<Goal>,
}

#[derive(Clone)]
pub struct Api {
    transport: Arc<dyn Transport>,
}

/// Percent-encodes everything outside the unreserved set.
pub fn encode(value: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

fn decode<T: DeserializeOwned>(reply: &Reply) -> Result<T, ApiError> {
    match reply.status {
        200..=299 => serde_json::from_str(&reply.body).map_err(|_| ApiError::Incompatible),
        401 => Err(ApiError::Unauthorized),
        404 => Err(ApiError::NotFound),
        429 => Err(ApiError::RateLimited),
        400..=499 => {
            let message = serde_json::from_str::<Value>(&reply.body)
                .ok()
                .and_then(|v| v.get("error")?.as_str().map(str::to_owned))
                .filter(|m| !m.is_empty() && m.len() <= 200);
            Err(message.map_or(ApiError::Server, ApiError::Rejected))
        }
        _ => Err(ApiError::Server),
    }
}

/// These routes always exist once Companion is live, so a 404 means it isn't.
fn or_not_launched(error: ApiError) -> ApiError {
    if error == ApiError::NotFound { ApiError::NotLaunched } else { error }
}

impl Api {
    pub fn new(transport: impl Transport + 'static) -> Self {
        Self { transport: Arc::new(transport) }
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        decode(&self.transport.send(&format!("/api/companion/{path}"), None)?)
    }

    fn get_core<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.get(path).map_err(or_not_launched)
    }

    pub fn profile(&self) -> Result<Profile, ApiError> {
        self.get_core("profile")
    }

    pub fn dashboard(&self) -> Result<Dashboard, ApiError> {
        self.get_core("dashboard")
    }

    pub fn matches(&self, offset: usize, limit: usize) -> Result<MatchPage, ApiError> {
        self.get_core(&format!("matches?limit={limit}&offset={offset}"))
    }

    pub fn match_detail(&self, id: &str) -> Result<MatchDetail, ApiError> {
        self.get(&format!("matches/{}", encode(id)))
    }

    pub fn agents(&self, period: Period) -> Result<Agents, ApiError> {
        self.get_core(&format!("agents?period={}", period.query()))
    }

    pub fn maps(&self, period: Period) -> Result<Maps, ApiError> {
        self.get_core(&format!("maps?period={}", period.query()))
    }

    /// Every kill and death. A site that doesn't have them yet has none to show.
    pub fn combat(&self, period: Period) -> Result<Combat, ApiError> {
        match self.get(&format!("combat?period={}", period.query())) {
            Err(ApiError::NotFound) => Ok(Combat::default()),
            reply => reply,
        }
    }

    pub fn progress(&self, period: Period) -> Result<Progress, ApiError> {
        self.get_core(&format!("progress?period={}", period.query()))
    }

    pub fn analytics(&self, period: Period) -> Result<Analytics, ApiError> {
        self.get_core(&format!("analytics?window={}", period.query()))
    }

    pub fn insights(&self) -> Result<Insights, ApiError> {
        self.get_core("insights")
    }

    pub fn pro(&self) -> Result<Pro, ApiError> {
        self.get_core("pro")
    }

    pub fn search_players(&self, term: &str) -> Result<PlayerSearch, ApiError> {
        self.get_core(&format!("players?q={}", encode(term)))
    }

    pub fn player(&self, handle: &str) -> Result<PublicPlayer, ApiError> {
        self.get(&format!("players/{}", encode(handle)))
    }

    fn post<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T, ApiError> {
        decode(&self.transport.send(&format!("/api/companion/{path}"), Some(body))?)
    }

    /// Whether VALORANT is connected. A site that can't do that yet says so.
    pub fn riot(&self) -> Result<RiotLink, ApiError> {
        match self.get("riot") {
            Err(ApiError::NotFound) => Ok(RiotLink::default()),
            reply => reply,
        }
    }

    /// Has the site fetch the next few matches from Riot.
    pub fn fetch_matches(&self) -> Result<Fetched, ApiError> {
        self.post("riot/sync", &json!({}))
    }

    pub fn teammates(&self) -> Result<Teammates, ApiError> {
        self.get_core("teammates")
    }

    /// The goals on the account.
    pub fn goals(&self) -> Result<Vec<Goal>, ApiError> {
        self.get::<Goals>("goals").map(|reply| reply.goals)
    }

    /// Replaces the goals on the account.
    pub fn save_goals(&self, goals: &[Goal]) -> Result<(), ApiError> {
        self.post::<Goals>("goals", &json!({ "goals": goals })).map(drop)
    }

    /// Makes a new invite code; any earlier one stops working.
    pub fn invite_teammate(&self) -> Result<Invite, ApiError> {
        self.post("teammates/invite", &json!({}))
    }

    pub fn join_teammate(&self, code: &str) -> Result<(), ApiError> {
        self.post::<Value>("teammates/join", &json!({ "code": code })).map(drop)
    }

    pub fn remove_teammate(&self, id: &str) -> Result<(), ApiError> {
        self.post::<Value>("teammates/remove", &json!({ "id": id })).map(drop)
    }

    /// Lists or unlists the signed-in member in player search.
    pub fn set_public(&self, public: bool) -> Result<bool, ApiError> {
        let reply = self.transport.send("/api/companion/visibility", Some(&json!({ "isPublic": public })))?;
        let value: Value = decode(&reply).map_err(or_not_launched)?;
        value.get("isPublic").and_then(Value::as_bool).ok_or(ApiError::Incompatible)
    }

    /// Trades a single-use browser code for a session token.
    pub fn exchange(&self, code: &str, verifier: &str) -> Result<String, ApiError> {
        let body = json!({ "code": code, "verifier": verifier });
        let reply = self.transport.send("/api/auth/desktop/exchange", Some(&body))?;
        if reply.status == 401 {
            return Err(ApiError::Rejected("That sign-in link expired. Choose Sign in with browser again.".into()));
        }
        let value: Value = decode(&reply)?;
        value
            .get("token")
            .and_then(Value::as_str)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .ok_or(ApiError::Incompatible)
    }

    /// Ends the session on the server.
    pub fn logout(&self) -> Result<(), ApiError> {
        let reply = self.transport.send("/api/auth/logout", Some(&json!({})))?;
        match reply.status {
            200..=299 | 401 => Ok(()),
            429 => Err(ApiError::RateLimited),
            _ => Err(ApiError::Server),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(u16, &'static str);
    impl Transport for Fixed {
        fn send(&self, _: &str, _: Option<&Value>) -> Result<Reply, ApiError> {
            Ok(Reply { status: self.0, body: self.1.into() })
        }
    }

    #[test]
    fn logout_checks_response_status() {
        assert_eq!(Api::new(Fixed(200, "{}")).logout(), Ok(()));
        assert_eq!(Api::new(Fixed(401, "{}")).logout(), Ok(()));
        assert_eq!(Api::new(Fixed(429, "{}")).logout(), Err(ApiError::RateLimited));
        assert_eq!(Api::new(Fixed(500, "{}")).logout(), Err(ApiError::Server));
    }

    #[test]
    fn statuses_map_to_actionable_errors() {
        let err = |s, b| Api::new(Fixed(s, b)).dashboard().unwrap_err();
        assert_eq!(err(401, "{}"), ApiError::Unauthorized);
        assert_eq!(err(404, r#"{"error":"not found"}"#), ApiError::NotLaunched);
        assert_eq!(err(429, ""), ApiError::RateLimited);
        assert_eq!(err(502, "<html>"), ApiError::Server);
        assert_eq!(err(302, ""), ApiError::Server);
        assert_eq!(err(200, "<html>"), ApiError::Incompatible);
        assert_eq!(err(400, r#"{"error":"Too long."}"#), ApiError::Rejected("Too long.".into()));
        assert_eq!(Api::new(Fixed(404, "{}")).match_detail("x").unwrap_err(), ApiError::NotFound);
    }

    #[test]
    fn exchange_reads_token_and_refusal() {
        assert_eq!(Api::new(Fixed(200, r#"{"token":"t"}"#)).exchange("c", "v").unwrap(), "t");
        assert_eq!(Api::new(Fixed(200, r#"{"token":""}"#)).exchange("c", "v"), Err(ApiError::Incompatible));
        assert!(matches!(Api::new(Fixed(401, "{}")).exchange("c", "v"), Err(ApiError::Rejected(_))));
    }

    #[test]
    fn encodes_riot_ids() {
        assert_eq!(encode("Nova #é/"), "Nova%20%23%C3%A9%2F");
    }
}
