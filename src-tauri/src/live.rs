//! Reads the player's own live game state from the Riot Client running on
//! this PC (the local API on 127.0.0.1, unlocked by the client's lockfile).
//! Only the signed-in player's presence is read: no other players' hidden
//! names, ranks or lobby data, and nothing is sent to remote Riot servers.
use base64::Engine;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveGame {
    /// offline (client not running) | menus | pregame (agent select) | ingame
    pub phase: String,
    pub map: Option<String>,
    pub queue: Option<String>,
    pub ally_score: Option<i64>,
    pub enemy_score: Option<i64>,
}

impl LiveGame {
    fn offline() -> Self {
        Self { phase: "offline".into(), map: None, queue: None, ally_score: None, enemy_score: None }
    }
}

/// `name:pid:port:password:protocol`
pub fn parse_lockfile(text: &str) -> Option<(u16, String)> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    if parts.len() < 5 { return None; }
    let port = parts[2].parse().ok()?;
    Some((port, parts[3].to_owned()))
}

fn text(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned)
}

/// Decodes the base64 `private` presence blob. Handles both the older flat
/// layout and the newer `matchPresenceData` / `partyPresenceData` layout.
pub fn parse_presence(private_b64: &str) -> Option<LiveGame> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(private_b64.trim()).ok()?;
    let data: Value = serde_json::from_slice(&bytes).ok()?;
    let matched = data.get("matchPresenceData").unwrap_or(&data);
    let party = data.get("partyPresenceData").unwrap_or(&data);
    let loop_state = text(matched.get("sessionLoopState"))?;
    let phase = match loop_state.as_str() {
        "INGAME" => "ingame",
        "PREGAME" => "pregame",
        _ => "menus",
    };
    let playing = phase != "menus";
    Some(LiveGame {
        phase: phase.into(),
        map: if playing { text(matched.get("matchMap")) } else { None },
        queue: text(matched.get("queueId")),
        ally_score: if phase == "ingame" { party.get("partyOwnerMatchScoreAllyTeam").and_then(Value::as_i64) } else { None },
        enemy_score: if phase == "ingame" { party.get("partyOwnerMatchScoreEnemyTeam").and_then(Value::as_i64) } else { None },
    })
}

#[cfg(windows)]
async fn read_live_game() -> Option<LiveGame> {
    let base = std::env::var("LOCALAPPDATA").ok()?;
    let lockfile = std::path::Path::new(&base).join("Riot Games").join("Riot Client").join("Config").join("lockfile");
    let (port, password) = parse_lockfile(&std::fs::read_to_string(lockfile).ok()?)?;
    // The Riot Client serves a self-signed certificate on loopback only.
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(std::time::Duration::from_secs(3))
        .build().ok()?;
    let base = format!("https://127.0.0.1:{port}");
    let get = |path: &str| client.get(format!("{base}{path}")).basic_auth("riot", Some(&password)).send();
    let session: Value = get("/chat/v1/session").await.ok()?.json().await.ok()?;
    let puuid = text(session.get("puuid"))?;
    let presences: Value = get("/chat/v4/presences").await.ok()?.json().await.ok()?;
    let mine = presences.get("presences")?.as_array()?.iter().find(|p| {
        p.get("puuid").and_then(Value::as_str) == Some(puuid.as_str())
            && p.get("product").and_then(Value::as_str) == Some("valorant")
    })?;
    parse_presence(mine.get("private")?.as_str()?)
}

#[cfg(not(windows))]
async fn read_live_game() -> Option<LiveGame> { None }

#[tauri::command]
pub async fn live_game_state(window: tauri::WebviewWindow) -> Result<LiveGame, String> {
    crate::platform_api::require_main_window(&window)?;
    // A missing client, lockfile or presence is simply "not playing".
    Ok(read_live_game().await.unwrap_or_else(LiveGame::offline))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn encode(value: Value) -> String {
        base64::engine::general_purpose::STANDARD.encode(value.to_string())
    }

    #[test]
    fn reads_the_lockfile() {
        assert_eq!(parse_lockfile("Riot Client:1234:51234:s3cret:https\n"), Some((51234, "s3cret".into())));
        assert_eq!(parse_lockfile("broken"), None);
    }

    #[test]
    fn parses_the_flat_presence_layout() {
        let game = parse_presence(&encode(json!({
            "sessionLoopState": "INGAME", "matchMap": "/Game/Maps/Ascent/Ascent", "queueId": "competitive",
            "partyOwnerMatchScoreAllyTeam": 7, "partyOwnerMatchScoreEnemyTeam": 5
        }))).unwrap();
        assert_eq!(game.phase, "ingame");
        assert_eq!(game.map.as_deref(), Some("/Game/Maps/Ascent/Ascent"));
        assert_eq!((game.ally_score, game.enemy_score), (Some(7), Some(5)));
    }

    #[test]
    fn parses_the_nested_presence_layout() {
        let game = parse_presence(&encode(json!({
            "matchPresenceData": { "sessionLoopState": "PREGAME", "matchMap": "/Game/Maps/Bonsai/Bonsai", "queueId": "unrated" },
            "partyPresenceData": { "partyOwnerMatchScoreAllyTeam": 0 }
        }))).unwrap();
        assert_eq!(game.phase, "pregame");
        assert_eq!(game.queue.as_deref(), Some("unrated"));
        assert_eq!(game.ally_score, None);
    }

    #[test]
    fn menus_hide_the_last_map() {
        let game = parse_presence(&encode(json!({ "sessionLoopState": "MENUS", "matchMap": "/Game/Maps/Ascent/Ascent" }))).unwrap();
        assert_eq!(game.phase, "menus");
        assert_eq!(game.map, None);
    }

    #[test]
    fn garbage_is_ignored() {
        assert_eq!(parse_presence("%%%"), None);
        assert_eq!(parse_presence(&encode(json!({ "nothing": true }))), None);
    }
}
