//! Optional own-agent enrichment. Credentials stay in native memory and are
//! sent only to an exact allowlisted Riot HTTPS host, never to Discord/CDNs.
use serde_json::Value;

pub async fn bounded_json(response: reqwest::Response) -> Option<Value> {
    let mut response = response.error_for_status().ok()?;
    const LIMIT: usize = 2 * 1024 * 1024;
    if response.content_length().is_some_and(|n| n > LIMIT as u64) { return None; }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len() + chunk.len() > LIMIT { return None; }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).ok()
}

pub fn uuid(value: &str) -> bool {
    value.len() == 36 && value.bytes().enumerate().all(|(i, c)| {
        if [8, 13, 18, 23].contains(&i) { c == b'-' } else { c.is_ascii_hexdigit() }
    })
}

fn game_host(sessions: &Value) -> Option<&'static str> {
    for session in sessions.as_object()?.values() {
        if session["productId"] != "valorant" { continue; }
        for arg in session["launchConfiguration"]["arguments"].as_array()? {
            let Some(region) = arg.as_str().and_then(|s| s.strip_prefix("-ares-deployment=")) else { continue; };
            return match region {
                "na" => Some("https://glz-na-1.na.a.pvp.net"),
                "latam" => Some("https://glz-latam-1.na.a.pvp.net"),
                "br" => Some("https://glz-br-1.na.a.pvp.net"),
                "eu" => Some("https://glz-eu-1.eu.a.pvp.net"),
                "ap" => Some("https://glz-ap-1.ap.a.pvp.net"),
                "kr" => Some("https://glz-kr-1.kr.a.pvp.net"),
                "pbe" => Some("https://glz-na-1.pbe.a.pvp.net"),
                _ => None,
            };
        }
    }
    None
}

/// Never return other players, names, subjects or their character choices.
fn own_agent<'a>(data: &'a Value, subject: &str, pregame: bool) -> Option<&'a str> {
    let players = if pregame { &data["AllyTeam"]["Players"] } else { &data["Players"] };
    let player = players.as_array()?.iter().find(|p| p["Subject"].as_str() == Some(subject))?;
    player["CharacterID"].as_str().filter(|id| uuid(id) && *id != "00000000-0000-0000-0000-000000000000")
}

pub struct AgentReader {
    metadata: Option<Value>,
    version: Option<String>,
    retry_at: Option<std::time::Instant>,
    local_client: Option<reqwest::Client>,
    remote_client: Option<reqwest::Client>,
}

impl Default for AgentReader {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentReader {
    pub fn new() -> Self {
        use std::time::Duration;
        let remote_client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .build()
            .ok();
        let local_client = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(2))
            .build()
            .ok();
        Self {
            metadata: None,
            version: None,
            retry_at: None,
            local_client,
            remote_client,
        }
    }

    pub async fn read(&mut self, game: &crate::live::LiveGame) -> Option<String> {
        if !matches!(game.phase.as_str(), "pregame" | "ingame") { return None; }
        // A fresh lookup each time avoids carrying an agent across matches or
        // agent changes in the Range. The caller throttles this to once/15s.
        tokio::time::timeout(std::time::Duration::from_secs(8), self.read_inner(game)).await.ok().flatten()
    }

    async fn read_inner(&mut self, game: &crate::live::LiveGame) -> Option<String> {
        use std::time::{Duration, Instant};
        let remote = self.remote_client.as_ref()?;
        if self.retry_at.map_or(true, |at| Instant::now() >= at) {
            self.retry_at = Some(Instant::now() + Duration::from_secs(300));
            let metadata = bounded_json(remote.get("https://valorant-api.com/v1/agents?isPlayableCharacter=true").send().await.ok()?).await?;
            let version = bounded_json(remote.get("https://valorant-api.com/v1/version").send().await.ok()?).await?;
            self.version = version["data"]["riotClientVersion"].as_str().map(str::to_owned);
            self.metadata = Some(metadata);
            self.retry_at = Some(Instant::now() + Duration::from_secs(3600));
        }
        let version = self.version.as_ref()?;
        let base = std::env::var("LOCALAPPDATA").ok()?;
        let lockfile = std::path::Path::new(&base).join("Riot Games/Riot Client/Config/lockfile");
        let (port, password) = crate::live::parse_lockfile(&std::fs::read_to_string(lockfile).ok()?)?;
        let local = self.local_client.as_ref()?;
        let get = |path: &str| local.get(format!("https://127.0.0.1:{port}{path}")).basic_auth("riot", Some(&password)).send();
        let sessions = bounded_json(get("/product-session/v1/external-sessions").await.ok()?).await?;
        let host = game_host(&sessions)?;
        let (auth, session) = tokio::join!(
            async { bounded_json(get("/entitlements/v1/token").await.ok()?).await },
            async { bounded_json(get("/chat/v1/session").await.ok()?).await },
        );
        let auth = auth?;
        let session = session?;
        let subject = auth["subject"].as_str().filter(|s| uuid(s))?;
        // Verify the local chat session and entitlement refer to the same user.
        if session["puuid"].as_str() != Some(subject) { return None; }
        let token = auth["accessToken"].as_str()?;
        let entitlement = auth["token"].as_str()?;
        static PLATFORM: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        let platform = PLATFORM.get_or_init(|| {
            base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                br#"{"platformType":"PC","platformOS":"Windows","platformOSVersion":"10.0.19042.1.256.64bit","platformChipset":"Unknown"}"#,
            )
        });
        let get = |path: &str| remote.get(format!("{host}{path}"))
            .bearer_auth(token).header("X-Riot-Entitlements-JWT", entitlement)
            .header("X-Riot-ClientVersion", version).header("X-Riot-ClientPlatform", platform.as_str()).send();
        let pregame = game.phase == "pregame";
        let phase = if pregame { "pregame" } else { "core-game" };
        let player = bounded_json(get(&format!("/{phase}/v1/players/{subject}")).await.ok()?).await?;
        let match_id = player["MatchID"].as_str().filter(|s| uuid(s))?;
        let matched = bounded_json(get(&format!("/{phase}/v1/matches/{match_id}")).await.ok()?).await?;
        if let Some(map) = game.map.as_deref() {
            if matched["MapID"].as_str().is_some_and(|m| m != map) { return None; }
        }
        let character = own_agent(&matched, subject, pregame)?;
        let row = self.metadata.as_ref()?["data"].as_array()?.iter().find(|a| a["uuid"].as_str() == Some(character))?;
        row["displayName"].as_str().map(str::to_owned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn own_player_only_and_no_unselected_agent() {
        let character = "add6443a-41bd-e414-f6ad-e58d267f4e95";
        let players = json!({"Players":[{"Subject":"other", "CharacterID":character}, {"Subject":"me", "CharacterID":"00000000-0000-0000-0000-000000000000"}]});
        assert_eq!(own_agent(&players, "me", false), None);
        assert_eq!(own_agent(&players, "absent", false), None);
        assert_eq!(own_agent(&json!({"AllyTeam":{"Players":[{"Subject":"me", "CharacterID":character}]}}), "me", true), Some(character));
        assert!(!uuid("../../secrets"));
    }
    #[test]
    fn region_is_pinned_not_interpolated() {
        let sessions = |r| json!({"session":{"productId":"valorant", "launchConfiguration":{"arguments":[format!("-ares-deployment={r}")]}}});
        assert_eq!(game_host(&sessions("ap")), Some("https://glz-ap-1.ap.a.pvp.net"));
        assert_eq!(game_host(&sessions("evil.com")), None);
        assert_eq!(game_host(&json!({})), None);
    }
}
