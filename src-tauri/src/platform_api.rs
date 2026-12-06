//! Strict native HTTPS boundary for the Windows Companion.
//! Session bearer tokens stay inside Rust memory. Passwords briefly pass from the
//! React login form through native IPC, but are never persisted or logged.
//! Website D1 owns account identity and every official match/tournament record.
use std::path::PathBuf;
use std::sync::Mutex;
use serde_json::{json, Value};
use tauri::State;

use crate::cache;

const API_ORIGIN: &str = "https://aventasgaming.com";
const CONNECT_ERROR: &str = "Could not connect to Aventas.";
const MAX_RESPONSE: usize = 2 * 1024 * 1024;

/// Tauri capabilities protect plugin commands, but app-defined commands must
/// explicitly restrict their callers: the overlay is a second webview.
pub fn require_main_window(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() != "main" {
        return Err("This operation is available only in the main Companion window.".into());
    }
    Ok(())
}

#[derive(Default)]
struct AuthStore {
    bearer: Option<String>,
    epoch: u64,
    /// Browser sign-in in progress: (state, verifier, epoch).
    browser: Option<(String, String, u64)>,
}

impl AuthStore {
    fn next_attempt(&mut self) -> u64 {
        self.epoch = self.epoch.wrapping_add(1);
        self.epoch
    }

    fn finish_login(&mut self, request_epoch: u64, bearer: String) -> bool {
        if self.epoch != request_epoch { return false; }
        self.bearer = Some(bearer);
        true
    }

    fn logout(&mut self) -> Option<String> {
        self.next_attempt();
        self.browser = None;
        self.bearer.take()
    }
}

pub struct ApiState {
    client: reqwest::Client,
    auth: Mutex<AuthStore>,
    /// Signed-in account id, used to pick this player's offline cache folder.
    account_id: Mutex<Option<String>>,
    cache_root: Mutex<Option<PathBuf>>,
}

impl ApiState {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(12))
            // Never forward an authenticated request to a redirected host.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("could not initialize HTTPS client");
        Self {
            client,
            auth: Mutex::new(AuthStore::default()),
            account_id: Mutex::new(None),
            cache_root: Mutex::new(None),
        }
    }

    pub fn set_cache_root(&self, root: PathBuf) {
        if let Ok(mut slot) = self.cache_root.lock() { *slot = Some(root); }
    }

    fn remember_account(&self, account: &Value) {
        let id = account.get("id").and_then(Value::as_str).map(str::to_owned);
        if let Ok(mut slot) = self.account_id.lock() { *slot = id; }
    }

    fn cache_folder(&self) -> Option<PathBuf> {
        let root = self.cache_root.lock().ok()?.clone()?;
        let id = self.account_id.lock().ok()?.clone()?;
        cache::account_folder(&root, &id)
    }

    fn token(&self) -> Result<String, String> {
        self.auth.lock().map_err(|_| "Session unavailable".to_owned())?
            .bearer.clone().ok_or_else(|| "Sign in to your Aventas account first.".to_owned())
    }
}

async fn read_json(response: reqwest::Response) -> Result<Value, String> {
    if !response.status().is_success() {
        return Err(if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            "Session expired or credentials were rejected.".into()
        } else if response.status() == reqwest::StatusCode::NOT_FOUND {
            "Requested Aventas resource was not found.".into()
        } else {
            "The Aventas service is temporarily unavailable.".into()
        });
    }
    if response.content_length().is_some_and(|size| size > MAX_RESPONSE as u64) {
        return Err("Website response exceeded the allowed size.".into());
    }
    let bytes = response.bytes().await.map_err(|_| "Could not read the website response.".to_owned())?;
    if bytes.len() > MAX_RESPONSE {
        return Err("Website response exceeded the allowed size.".into());
    }
    serde_json::from_slice(&bytes).map_err(|_| "Website sent an invalid response.".into())
}

#[tauri::command]
pub async fn desktop_login(
    state: State<'_, ApiState>,
    window: tauri::WebviewWindow,
    email: String,
    password: String,
) -> Result<Value, String> {
    require_main_window(&window)?;
    let email = email.trim().to_lowercase();
    if !email.contains('@') || email.len() > 254 || password.is_empty() || password.len() > 1024 {
        return Err("Enter a valid email and password.".into());
    }
    let request_epoch = state.auth.lock()
        .map_err(|_| "Session unavailable".to_owned())?.next_attempt();
    let response = state.client.post(format!("{API_ORIGIN}/api/auth/login"))
        .json(&json!({ "email": email, "password": password }))
        .send().await.map_err(|_| CONNECT_ERROR.to_owned())?;
    let mut data = read_json(response).await?;
    let bearer = data.get("token").and_then(Value::as_str)
        .filter(|s| s.len() >= 32 && s.len() <= 512)
        .ok_or_else(|| "Aventas did not return a valid session.".to_owned())?
        .to_owned();
    let account = data.get_mut("account").ok_or_else(|| "Account response missing.".to_owned())?.take();
    if !account.get("id").is_some_and(Value::is_string) || !account.get("name").is_some_and(Value::is_string) {
        return Err("Account response is invalid.".into());
    }
    // Serialize login completion with logout and competing login attempts.
    let mut auth = state.auth.lock().map_err(|_| "Session unavailable".to_owned())?;
    if !auth.finish_login(request_epoch, bearer) {
        return Err("This sign-in attempt was superseded.".into());
    }
    drop(auth);
    state.remember_account(&account);
    // Only the account summary enters the webview; never send back the bearer.
    Ok(account)
}

async fn authorized_get(state: &ApiState, endpoint: &str) -> Result<Value, String> {
    let bearer = state.token()?;
    let response = state.client.get(format!("{API_ORIGIN}{endpoint}"))
        .bearer_auth(&bearer)
        .send().await.map_err(|_| CONNECT_ERROR.to_owned())?;
    let unauthorized = response.status() == reqwest::StatusCode::UNAUTHORIZED;
    if unauthorized {
        // Revoked/expired session is not reused for another request.
        if let Ok(mut auth) = state.auth.lock() {
            if auth.bearer.as_deref() == Some(bearer.as_str()) {
                auth.logout();
            }
        }
    }
    let data = read_json(response).await?;
    // Logout or a second login may have replaced this bearer while the
    // request was pending. Never deliver the previous user's data to React.
    if state.token().ok().as_deref() != Some(bearer.as_str()) {
        return Err("The account changed during this request. Retry.".into());
    }
    Ok(data)
}

#[tauri::command]
pub async fn desktop_account(state: State<'_, ApiState>, window: tauri::WebviewWindow) -> Result<Value, String> {
    require_main_window(&window)?;
    let response = authorized_get(&state, "/api/me").await?;
    let account = response.get("account").cloned().ok_or_else(|| "Account data unavailable.".to_owned())?;
    state.remember_account(&account);
    Ok(account)
}

/// Only reviewed, user-scoped endpoints are reachable with the current session.
/// Arbitrary URLs, query strings, and admin operations cannot be supplied by React.
#[tauri::command]
pub async fn desktop_companion_data(
    state: State<'_, ApiState>,
    window: tauri::WebviewWindow,
    endpoint: String,
) -> Result<Value, String> {
    require_main_window(&window)?;
    let path = match endpoint.as_str() {
        "profile" => "/api/companion/profile",
        "dashboard" => "/api/companion/dashboard",
        "matches" => "/api/companion/matches?limit=100",
        "agents" => "/api/companion/agents",
        "maps" => "/api/companion/maps",
        "progress" => "/api/companion/progress",
        "insights" => "/api/companion/insights",
        "pro" => "/api/companion/pro",
        "analytics" => "/api/companion/analytics",
        _ => return Err("Unsupported Companion endpoint.".into()),
    };
    match authorized_get(&state, path).await {
        Ok(data) => {
            if let Some(folder) = state.cache_folder() {
                let _ = cache::write(&folder, &endpoint, &data);
            }
            Ok(data)
        }
        // Network down: show the last synced copy instead of an empty page.
        Err(error) if error == CONNECT_ERROR => state.cache_folder()
            .and_then(|folder| cache::read(&folder, &endpoint))
            .ok_or(error),
        Err(error) => Err(error),
    }
}

fn random_hex(bytes: usize) -> Result<String, String> {
    let mut buffer = vec![0u8; bytes];
    getrandom::fill(&mut buffer).map_err(|_| "Could not start sign-in.".to_owned())?;
    Ok(buffer.iter().map(|b| format!("{b:02x}")).collect())
}

fn sha256_hex(value: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(value.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Parses `aventas://auth?code=..&state=..`; anything else is ignored.
pub fn parse_auth_link(link: &str) -> Option<(String, String)> {
    let url = url::Url::parse(link).ok()?;
    if url.scheme() != "aventas" || url.host_str() != Some("auth") { return None; }
    let mut code = None;
    let mut state = None;
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "code" => code = Some(value.into_owned()),
            "state" => state = Some(value.into_owned()),
            _ => {}
        }
    }
    let code = code.filter(|c| c.len() == 64 && c.bytes().all(|b| b.is_ascii_hexdigit()))?;
    Some((code, state?))
}

/// Opens the website so the player can approve this app in their browser,
/// where Turnstile and two-step verification already work.
#[tauri::command]
pub fn desktop_browser_login_start(
    app: tauri::AppHandle,
    state: State<'_, ApiState>,
    window: tauri::WebviewWindow,
) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    require_main_window(&window)?;
    let verifier = random_hex(32)?;
    let link_state = random_hex(16)?;
    let challenge = sha256_hex(&verifier);
    {
        let mut auth = state.auth.lock().map_err(|_| "Session unavailable".to_owned())?;
        let epoch = auth.next_attempt();
        auth.browser = Some((link_state.clone(), verifier, epoch));
    }
    app.opener()
        .open_url(format!("{API_ORIGIN}/desktop-link?challenge={challenge}&state={link_state}"), None::<&str>)
        .map_err(|_| "Could not open your browser.".to_owned())
}

/// Finishes browser sign-in when Windows hands the aventas:// link back.
pub async fn complete_browser_login(state: &ApiState, link: &str) -> Result<Value, String> {
    let (code, link_state) = parse_auth_link(link).ok_or_else(|| "Not a sign-in link.".to_owned())?;
    let (verifier, epoch) = {
        let mut auth = state.auth.lock().map_err(|_| "Session unavailable".to_owned())?;
        match auth.browser.take() {
            Some((expected, verifier, epoch)) if expected == link_state => (verifier, epoch),
            other => {
                auth.browser = other;
                return Err("This sign-in link was not started from this app.".into());
            }
        }
    };
    let response = state.client.post(format!("{API_ORIGIN}/api/auth/desktop/exchange"))
        .json(&json!({ "code": code, "verifier": verifier }))
        .send().await.map_err(|_| CONNECT_ERROR.to_owned())?;
    let data = read_json(response).await?;
    let bearer = data.get("token").and_then(Value::as_str)
        .filter(|s| s.len() >= 32 && s.len() <= 512)
        .ok_or_else(|| "Aventas did not return a valid session.".to_owned())?
        .to_owned();
    if !state.auth.lock().map_err(|_| "Session unavailable".to_owned())?.finish_login(epoch, bearer) {
        return Err("This sign-in attempt was superseded.".into());
    }
    let me = authorized_get(state, "/api/me").await?;
    let account = me.get("account").cloned().ok_or_else(|| "Account data unavailable.".to_owned())?;
    state.remember_account(&account);
    Ok(account)
}

#[tauri::command]
pub async fn desktop_logout(state: State<'_, ApiState>, window: tauri::WebviewWindow) -> Result<(), String> {
    require_main_window(&window)?;
    // Fail closed locally even if website network logout cannot be delivered.
    let token = state.auth.lock().map_err(|_| "Session unavailable".to_owned())?.logout();
    if let Some(folder) = state.cache_folder() { cache::clear(&folder); }
    if let Ok(mut slot) = state.account_id.lock() { *slot = None; }
    if let Some(bearer) = token {
        let _ = state.client.post(format!("{API_ORIGIN}/api/auth/logout"))
            .bearer_auth(bearer).send().await;
    }
    Ok(())
}

#[tauri::command]
pub async fn fetch_public_tournaments(state: State<'_, ApiState>, window: tauri::WebviewWindow) -> Result<Value, String> {
    require_main_window(&window)?;
    let response = state.client.get(format!("{API_ORIGIN}/api/tournaments"))
        .send().await.map_err(|_| "Tournament website unavailable.".to_owned())?;
    let data = read_json(response).await?;
    if !data.get("tournaments").is_some_and(Value::is_array) {
        return Err("Invalid tournament listing response.".into());
    }
    Ok(data)
}

#[tauri::command]
pub async fn fetch_public_tournament_detail(
    state: State<'_, ApiState>,
    window: tauri::WebviewWindow,
    slug: String,
) -> Result<Value, String> {
    require_main_window(&window)?;
    let valid = (2..=60).contains(&slug.len())
        && !slug.starts_with('-')
        && slug.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
    if !valid { return Err("Invalid tournament identifier.".into()); }
    let response = state.client
        .get(format!("{API_ORIGIN}/api/tournaments/{slug}"))
        .send().await.map_err(|_| "Tournament website unavailable.".to_owned())?;
    let data = read_json(response).await?;
    if data.get("tournament").and_then(|v| v.get("slug")).and_then(Value::as_str) != Some(slug.as_str())
        || !data.get("matches").is_some_and(Value::is_array)
        || !data.get("teams").is_some_and(Value::is_array)
    {
        return Err("Invalid official bracket response.".into());
    }
    Ok(data)
}

#[tauri::command]
pub async fn search_public_players(
    state: State<'_, ApiState>,
    window: tauri::WebviewWindow,
    query: String,
) -> Result<Value, String> {
    require_main_window(&window)?;
    let query = query.trim();
    if query.chars().count() < 2 || query.chars().count() > 40 ||
       query.chars().any(|c| c.is_control()) {
        return Err("Search must contain 2–40 visible characters.".into());
    }
    let response = state.client.get(format!("{API_ORIGIN}/api/companion/players"))
        .query(&[("q", query)])
        .send().await.map_err(|_| "Player directory unavailable.".to_owned())?;
    let data = read_json(response).await?;
    if !data.get("players").is_some_and(Value::is_array) {
        return Err("Invalid player search response.".into());
    }
    Ok(data)
}

#[tauri::command]
pub async fn fetch_public_player(
    state: State<'_, ApiState>,
    window: tauri::WebviewWindow,
    handle: String,
) -> Result<Value, String> {
    require_main_window(&window)?;
    if handle.len() != 18 || !handle.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
        return Err("Invalid public player handle.".into());
    }
    let response = state.client.get(format!("{API_ORIGIN}/api/companion/players/{handle}"))
        .send().await.map_err(|_| "Player profile unavailable.".to_owned())?;
    let data = read_json(response).await?;
    if !data.get("player").is_some_and(Value::is_object) {
        return Err("Invalid public player profile response.".into());
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    // Static allowlists are deliberately narrower than the URL/path syntax
    // accepted by the generic HTTP client. These tests protect the surface.
    #[test]
    fn platform_origin_is_https() {
        assert_eq!(super::API_ORIGIN, "https://aventasgaming.com");
    }

    const _: () = assert!(super::MAX_RESPONSE <= 2 * 1024 * 1024);

    #[test]
    fn parses_only_well_formed_sign_in_links() {
        let code = "a".repeat(64);
        assert_eq!(
            super::parse_auth_link(&format!("aventas://auth?code={code}&state=abc")),
            Some((code.clone(), "abc".to_owned())),
        );
        assert_eq!(super::parse_auth_link(&format!("aventas://other?code={code}&state=abc")), None);
        assert_eq!(super::parse_auth_link("aventas://auth?code=short&state=abc"), None);
        assert_eq!(super::parse_auth_link(&format!("https://auth?code={code}&state=abc")), None);
    }

    #[test]
    fn challenge_is_sha256_hex() {
        assert_eq!(super::sha256_hex("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn login_after_logout_cannot_restore_an_old_session() {
        let mut store = super::AuthStore::default();
        let old_attempt = store.next_attempt();
        assert!(store.logout().is_none());
        assert!(!store.finish_login(old_attempt, "old-token".to_owned()));
        assert!(store.bearer.is_none());
    }

    #[test]
    fn a_newer_login_suppresses_an_older_in_flight_request() {
        let mut store = super::AuthStore::default();
        let first = store.next_attempt();
        let second = store.next_attempt();
        assert!(!store.finish_login(first, "A".to_owned()));
        assert!(store.finish_login(second, "B".to_owned()));
        assert_eq!(store.logout().as_deref(), Some("B"));
        assert!(store.bearer.is_none());
    }
}


/// Only a validated website tournament link may be opened from the desktop.
#[tauri::command]
pub fn open_official_tournament(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    slug: String,
) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    require_main_window(&window)?;
    let valid = (2..=60).contains(&slug.len())
        && !slug.starts_with('-')
        && slug.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
    if !valid { return Err("Invalid tournament identifier.".into()); }
    let url = format!("{API_ORIGIN}/tournaments/{slug}");
    app.opener().open_url(url, None::<&str>)
        .map_err(|_| "Unable to open the Aventas website in your browser.".to_string())
}


/// Only the signed-in account may opt its own public directory profile in/out.
/// The website resolves the user identity from the bearer token. The desktop
/// cannot choose another member ID and never receives privileged tokens.
#[tauri::command]
pub async fn desktop_set_profile_visibility(
    state: State<'_, ApiState>,
    window: tauri::WebviewWindow,
    is_public: bool,
) -> Result<bool, String> {
    require_main_window(&window)?;
    let bearer = state.token()?;
    let response = state.client.post(format!("{API_ORIGIN}/api/companion/visibility"))
        .bearer_auth(&bearer)
        .json(&json!({ "isPublic": is_public }))
        .send().await.map_err(|_| "Unable to update website privacy settings.".to_string())?;
    let data = read_json(response).await?;
    if state.token().ok().as_deref() != Some(bearer.as_str()) {
        return Err("Account changed during the privacy update.".into());
    }
    let confirmed = data.get("isPublic").and_then(Value::as_bool)
        .ok_or_else(|| "The website did not confirm the privacy update.".to_string())?;
    if confirmed != is_public {
        return Err("The website returned a different visibility state.".into());
    }
    Ok(confirmed)
}
