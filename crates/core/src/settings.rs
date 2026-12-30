//! Preferences, stored as JSON in the user's roaming app data.

use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::goals::{Goal, Sync};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub close_to_tray: bool,
    pub start_with_windows: bool,
    pub watch_game: bool,
    /// Show the recap window once a finished session's matches arrive.
    pub recap: bool,
    /// Show a recap of the week before, once each week.
    pub weekly_recap: bool,
    pub check_updates: bool,
    /// Show on Discord that VALORANT is being played.
    pub discord: bool,
    pub goals: Vec<Goal>,
    pub goals_sync: Sync,
    /// The member has been through the first-run welcome.
    pub welcomed: bool,
    /// The week, by its first moment, in which the last weekly recap was due.
    pub week: Option<i64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            close_to_tray: true,
            start_with_windows: false,
            watch_game: true,
            recap: true,
            weekly_recap: true,
            check_updates: true,
            discord: true,
            goals: Vec::new(),
            goals_sync: Sync::New,
            welcomed: false,
            week: None,
        }
    }
}

pub fn default_path() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA")?)
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".config")
    };
    Some(base.join("Aventas Companion").join("settings.json"))
}

impl Settings {
    /// A missing or damaged file means defaults, never a failed launch.
    pub fn load(path: &Path) -> Self {
        fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// Writes beside the target and renames, so a crash cannot truncate it.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temporary, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_survives_damage() {
        let dir = std::env::temp_dir().join(format!("aventas-settings-{}", std::process::id()));
        let path = dir.join("nested").join("settings.json");
        assert_eq!(Settings::load(&path), Settings::default());
        let changed = Settings { close_to_tray: false, start_with_windows: true, ..Settings::default() };
        changed.save(&path).unwrap();
        assert_eq!(Settings::load(&path), changed);
        fs::write(&path, b"{\"close_to_tray\":false,\"future\":1}").unwrap();
        assert!(!Settings::load(&path).close_to_tray);
        assert!(Settings::load(&path).watch_game);
        fs::write(&path, b"{oops").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        fs::remove_dir_all(dir).unwrap();
    }
}
