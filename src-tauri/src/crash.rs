//! Local crash reports. Nothing leaves the machine: reports are plain text
//! files the player can open or copy into a bug report.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

const KEEP: usize = 20;
const MAX_FIELD: usize = 8_000;

static DIR: OnceLock<PathBuf> = OnceLock::new();

#[derive(serde::Serialize)]
pub struct CrashReport {
    pub name: String,
    pub saved_at: u64,
    pub text: String,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn clip(text: &str) -> &str {
    match text.char_indices().nth(MAX_FIELD) {
        Some((cut, _)) => &text[..cut],
        None => text,
    }
}

/// Writes one report and trims the folder to the newest `KEEP` files.
pub fn write_report(dir: &Path, kind: &str, body: &str) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let stamp = now();
    let mut path = dir.join(format!("{kind}-{stamp}.txt"));
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{kind}-{stamp}-{n}.txt"));
        n += 1;
    }
    let text = format!(
        "Aventas Companion {}\nKind: {kind}\nTime (unix): {stamp}\nOS: {}\n\n{}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        clip(body)
    );
    fs::write(&path, text)?;
    let mut files = list(dir);
    files.sort_by_key(|(_, saved)| std::cmp::Reverse(*saved));
    for (old, _) in files.into_iter().skip(KEEP) {
        let _ = fs::remove_file(old);
    }
    Ok(path)
}

fn list(dir: &Path) -> Vec<(PathBuf, u64)> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "txt"))
        .map(|e| {
            let saved = e.metadata().and_then(|m| m.modified()).ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs()).unwrap_or(0);
            (e.path(), saved)
        })
        .collect()
}

/// Records Rust panics. Release builds abort on panic, so the hook is the
/// only chance to save what happened.
pub fn install(dir: PathBuf) {
    let _ = DIR.set(dir);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(dir) = DIR.get() {
            let trace = std::backtrace::Backtrace::force_capture();
            let _ = write_report(dir, "crash", &format!("{info}\n\n{trace}"));
        }
        previous(info);
    }));
}

/// The window reports render errors and unhandled promise rejections here.
#[tauri::command]
pub fn record_ui_error(window: tauri::WebviewWindow, message: String, stack: Option<String>) -> Result<(), String> {
    crate::platform_api::require_main_window(&window)?;
    let dir = DIR.get().ok_or("Crash reports are unavailable.")?;
    let body = format!("{}\n\n{}", clip(&message), clip(stack.as_deref().unwrap_or("")));
    write_report(dir, "ui-error", &body).map(|_| ()).map_err(|_| "Could not save the report.".into())
}

#[tauri::command]
pub fn crash_reports(window: tauri::WebviewWindow) -> Result<Vec<CrashReport>, String> {
    crate::platform_api::require_main_window(&window)?;
    let Some(dir) = DIR.get() else { return Ok(Vec::new()) };
    let mut files = list(dir);
    files.sort_by_key(|(_, saved)| std::cmp::Reverse(*saved));
    Ok(files.into_iter().take(KEEP).filter_map(|(path, saved_at)| {
        Some(CrashReport {
            name: path.file_name()?.to_string_lossy().into_owned(),
            saved_at,
            text: fs::read_to_string(&path).ok()?,
        })
    }).collect())
}

#[tauri::command]
pub fn clear_crash_reports(window: tauri::WebviewWindow) -> Result<(), String> {
    crate::platform_api::require_main_window(&window)?;
    if let Some(dir) = DIR.get() {
        for (path, _) in list(dir) { let _ = fs::remove_file(path); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_newest_reports() {
        let dir = std::env::temp_dir().join(format!("aventas-crash-test-{}", now()));
        for i in 0..(KEEP + 5) { write_report(&dir, "ui-error", &format!("error {i}")).unwrap(); }
        assert_eq!(list(&dir).len(), KEEP);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn clips_long_text_on_a_char_boundary() {
        let long = "é".repeat(MAX_FIELD + 10);
        assert_eq!(clip(&long).chars().count(), MAX_FIELD);
    }
}
