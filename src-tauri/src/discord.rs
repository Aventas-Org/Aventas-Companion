//! Native background presence: independent of WebView visibility and login.
use crate::live::LiveGame;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use tauri::Manager;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config { pub enabled: bool, pub application_id: String }
impl Default for Config {
    fn default() -> Self {
        Self { enabled: true, application_id: option_env!("AVENTAS_DISCORD_APPLICATION_ID").unwrap_or("1538783794142904410").into() }
    }
}
pub fn valid_id(id: &str) -> bool {
    (17..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()) && id.parse::<u64>().is_ok_and(|id| id > 0)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub config: Config,
    pub status: String,
    pub game: LiveGame,
    pub details: Option<String>,
    pub description: Option<String>,
}

pub struct PresenceState {
    inner: Mutex<Snapshot>,
    path: Option<PathBuf>,
    pub changed: tokio::sync::Notify,
}
impl PresenceState {
    pub fn new(path: Option<PathBuf>) -> Self {
        let config = match path.as_ref().and_then(|p| std::fs::read(p).ok()) {
            Some(bytes) => serde_json::from_slice::<Config>(&bytes).unwrap_or(Config { enabled: false, ..Config::default() }),
            None => Config::default(),
        };
        Self { inner: Mutex::new(Snapshot { config, status: "starting".into(), game: LiveGame::offline(), details: None, description: None }), path, changed: tokio::sync::Notify::new() }
    }
    pub fn snapshot(&self) -> Snapshot { self.inner.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    fn update(&self, game: LiveGame, status: &str, activity: Option<&Value>) {
        let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        state.game = game;
        state.status = status.into();
        state.details = activity.and_then(|a| a["details"].as_str()).map(str::to_owned);
        state.description = activity.and_then(|a| a["state"].as_str()).map(str::to_owned);
    }
}

#[tauri::command]
pub fn discord_presence_status(window: tauri::WebviewWindow, state: tauri::State<'_, PresenceState>) -> Result<Snapshot, String> {
    crate::platform_api::require_main_window(&window)?;
    Ok(state.snapshot())
}
#[tauri::command]
pub fn set_discord_presence(window: tauri::WebviewWindow, state: tauri::State<'_, PresenceState>, config: Config) -> Result<Snapshot, String> {
    crate::platform_api::require_main_window(&window)?;
    let config = Config { application_id: config.application_id.trim().into(), ..config };
    if !config.application_id.is_empty() && !valid_id(&config.application_id) { return Err("Enter a valid Discord Application ID (17–20 digits). No token is needed.".into()); }
    let mut snapshot = state.inner.lock().map_err(|_| "Presence settings are unavailable")?;
    let path = state.path.as_ref().ok_or("Cannot save Discord settings on this device")?;
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|_| "Could not save Discord settings")?; }
    std::fs::write(path, serde_json::to_vec(&config).map_err(|_| "Could not save Discord settings")?).map_err(|_| "Could not save Discord settings")?;
    snapshot.config = config;
    snapshot.status = "starting".into();
    snapshot.details = None;
    snapshot.description = None;
    let result = snapshot.clone();
    drop(snapshot);
    state.changed.notify_one();
    Ok(result)
}

fn clip(text: &str) -> String {
    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
    let mut end = clean.len().min(128);
    while !clean.is_char_boundary(end) { end -= 1; }
    clean[..end].to_owned()
}
fn map_label(path: &str) -> String {
    static MAPS: OnceLock<Value> = OnceLock::new();
    let maps = MAPS.get_or_init(|| serde_json::from_str(include_str!("../../src/data/presence-maps.json")).unwrap_or_default());
    maps[path].as_str().unwrap_or_else(|| path.rsplit('/').find(|s| !s.is_empty()).unwrap_or("Unknown map")).into()
}
fn queue_label(queue: Option<&str>) -> &str {
    match queue.unwrap_or("") {
        "competitive" => "Competitive", "unrated" => "Unrated", "swiftplay" => "Swiftplay",
        "spikerush" => "Spike Rush", "deathmatch" => "Deathmatch", "hurm" => "Team Deathmatch",
        "ggteam" => "Escalation", "snowball" => "Snowball Fight", "onefa" => "Replication",
        "premier" => "Premier", "custom" | "" => "Custom Game", other => other,
    }
}
pub fn activity(game: &LiveGame) -> Option<Value> {
    if game.phase == "offline" { return None; }
    let range = game.provisioning_flow.as_deref() == Some("ShootingRange") || game.map.as_deref().is_some_and(|m| m.to_lowercase().contains("/range"));
    let map = game.map.as_deref().map(map_label);
    let details = if game.phase == "menus" {
        if game.matchmaking { format!("VALORANT · Queuing {}", queue_label(game.queue.as_deref())) } else { "VALORANT · In menus".into() }
    } else if range { "VALORANT · The Range".into() }
    else { format!("{} · {}", queue_label(game.queue.as_deref()), map.as_deref().unwrap_or("Loading map")) };
    let mut description = vec![if game.phase == "pregame" { "Agent select".to_string() } else if range { "Practicing".into() } else if game.phase == "ingame" { "In match".into() } else if game.matchmaking { "Finding a match".into() } else { "Ready to play".into() }];
    if matches!(game.phase.as_str(), "pregame" | "ingame") {
        if let Some(agent) = &game.agent { description.push(agent.clone()); }
        if game.phase == "ingame" && !range {
            if let (Some(ally), Some(enemy)) = (game.ally_score, game.enemy_score) {
                // These are team scores, not a round counter or inferred phase.
                description.push(format!("{ally} – {enemy}"));
            }
        }
    }
    Some(json!({"details":clip(&details), "state":clip(&description.join(" · ")), "type":0,
        "buttons":[{"label":"Aventas Gaming", "url":"https://aventasgaming.com"}]}))
}

pub fn start(app: tauri::AppHandle) {
    #[cfg(windows)]
    tauri::async_runtime::spawn(run(app));
    #[cfg(not(windows))]
    app.state::<PresenceState>().update(LiveGame::offline(), "unsupported", None);
}

#[cfg(windows)]
async fn run(app: tauri::AppHandle) {
    use std::time::{Duration, Instant};
    let state = app.state::<PresenceState>();
    let mut pipe = None;
    let mut active_id = String::new();
    let mut nonce = 0u64;
    let mut agent_reader = crate::riot_agent::AgentReader::default();
    let mut last_sent = Instant::now() - Duration::from_secs(60);
    let mut last_agent = Instant::now() - Duration::from_secs(60);
    let mut previous = LiveGame::offline();
    loop {
        let config = state.snapshot().config;
        if active_id != config.application_id || !config.enabled {
            if let Some(mut old) = pipe.take() { nonce += 1; let _ = crate::discord_ipc::publish(&mut old, None, nonce).await; }
            active_id.clone_from(&config.application_id);
        }
        let game = tokio::select! {
            _ = state.changed.notified() => continue,
            game = tokio::time::timeout(Duration::from_secs(8), crate::live::read_live_game()) => game.ok().flatten().unwrap_or_else(LiveGame::offline),
        };
        let mut game = game;
        if config.enabled && valid_id(&config.application_id) && (last_agent.elapsed() >= Duration::from_secs(15) || previous.phase != game.phase || previous.map != game.map) {
            game.agent = tokio::select! {
                _ = state.changed.notified() => continue,
                agent = agent_reader.read(&game) => agent,
            };
            last_agent = Instant::now();
        } else if config.enabled && game.phase == previous.phase && game.map == previous.map && game.queue == previous.queue {
            game.agent.clone_from(&previous.agent);
        }
        if state.snapshot().config != config { continue; }
        let payload = activity(&game);
        let status = if !config.enabled { "disabled" }
        else if !valid_id(&config.application_id) { "not_configured" }
        else if payload.is_none() {
            if let Some(mut old) = pipe.take() { nonce += 1; let _ = crate::discord_ipc::publish(&mut old, None, nonce).await; }
            "waiting_for_game"
        } else {
            if pipe.is_none() { pipe = crate::discord_ipc::connect(&config.application_id).await.ok(); }
            if let Some(connection) = &mut pipe {
                if last_sent.elapsed() >= Duration::from_secs(15) || state.snapshot().status != "connected" {
                    nonce += 1;
                    if crate::discord_ipc::publish(connection, payload.as_ref(), nonce).await.is_err() { pipe = None; }
                    last_sent = Instant::now();
                }
            }
            if pipe.is_some() { "connected" } else { "waiting_for_discord" }
        };
        let changed = game != previous;
        state.update(game.clone(), status, if status == "connected" { payload.as_ref() } else { None });
        if changed {
            use tauri::Emitter;
            let _ = app.emit("live-game-changed", &game);
        }
        previous = game;
        tokio::select! {
            _ = state.changed.notified() => {},
            _ = tokio::time::sleep(Duration::from_secs(5)) => {},
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> LiveGame { LiveGame { phase:"ingame".into(), map:Some("/Game/Maps/Bonsai/Bonsai".into()), queue:Some("swiftplay".into()), ally_score:Some(3), enemy_score:Some(2), agent:Some("Jett".into()), provisioning_flow:None, matchmaking:false } }
    #[test]
    fn match_range_agent_select_menus_and_exit() {
        let mut g = game();
        let a = activity(&g).unwrap();
        assert_eq!(a["details"], "Swiftplay · Split");
        assert_eq!(a["state"], "In match · Jett · 3 – 2");
        g.provisioning_flow = Some("ShootingRange".into());
        assert_eq!(activity(&g).unwrap()["details"], "VALORANT · The Range");
        assert_eq!(activity(&g).unwrap()["state"], "Practicing · Jett");
        g.provisioning_flow = None;
        g.phase = "pregame".into();
        assert_eq!(activity(&g).unwrap()["state"], "Agent select · Jett");
        g.phase = "menus".into();
        assert_eq!(activity(&g).unwrap()["state"], "Ready to play");
        g.matchmaking = true;
        assert_eq!(activity(&g).unwrap()["details"], "VALORANT · Queuing Swiftplay");
        assert!(activity(&LiveGame::offline()).is_none());
    }
    #[test]
    fn modes_and_unknown_modes_are_preserved() {
        for (queue, label) in [("competitive","Competitive"),("hurm","Team Deathmatch"),("onefa","Replication"),("custom","Custom Game"),("newmode","newmode")] { assert_eq!(queue_label(Some(queue)),label); }
        let mut g = game(); g.agent = None; g.ally_score = None;
        assert_eq!(activity(&g).unwrap()["state"], "In match");
    }
    #[test]
    fn validates_ids_and_utf8_limits() {
        assert!(valid_id("123456789012345678"));
        for id in ["", "bot-token", "123", "00000000000000000", "99999999999999999999"] { assert!(!valid_id(id)); }
        assert!(clip(&"界".repeat(100)).len() <= 128);
        assert_eq!(clip("a\nb"), "ab");
    }
}
