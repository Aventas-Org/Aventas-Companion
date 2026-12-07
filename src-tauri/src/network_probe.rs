//! On-demand HTTPS latency diagnostics against a fixed public endpoint.
//! Never uses the player session, arbitrary targets, or game process data.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::State;

const HEALTH_URL: &str = "https://aventasgaming.com/api/health";
const MAX_BODY: usize = 16 * 1024;

pub struct ProbeState {
    client: reqwest::Client,
    busy: AtomicBool,
}

impl ProbeState {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(4))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("could not initialize diagnostic HTTPS client"),
            busy: AtomicBool::new(false),
        }
    }
}

struct ProbeGuard<'a>(&'a AtomicBool);
impl Drop for ProbeGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[tauri::command]
pub async fn probe_aventas_connection(
    state: State<'_, ProbeState>,
    window: tauri::WebviewWindow,
) -> Result<u64, String> {
    crate::platform_api::require_main_window(&window)?;
    if state.busy.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
        return Err("A connection probe is already running.".into());
    }
    let _guard = ProbeGuard(&state.busy);
    let start = Instant::now();
    let mut response = state.client.get(HEALTH_URL)
        .header(reqwest::header::ACCEPT, "application/json")
        .header(reqwest::header::CACHE_CONTROL, "no-cache")
        .send().await.map_err(|_| "Connection failed or timed out.".to_owned())?;
    if !response.status().is_success() {
        return Err("Aventas health endpoint unavailable.".into());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "Response interrupted.".to_owned())? {
        if body.len().saturating_add(chunk.len()) > MAX_BODY {
            return Err("Unexpected health response.".into());
        }
        body.extend_from_slice(&chunk);
    }
    let payload: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|_| "Unexpected health response.".to_owned())?;
    if payload.get("ok").and_then(serde_json::Value::as_bool) != Some(true) {
        return Err("Aventas health check unsuccessful.".into());
    }
    Ok(start.elapsed().as_millis() as u64)
}
