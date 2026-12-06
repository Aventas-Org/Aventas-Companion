//! On-disk cache of the signed-in player's Companion data.
//! Holds website responses only (stats, matches); the session token is never
//! written. Each account gets its own folder, which is deleted on sign-out.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Account ids come from the website; keep only safe filename characters so a
/// crafted id can never escape the cache folder.
pub fn account_folder(root: &Path, account_id: &str) -> Option<PathBuf> {
    let safe: String = account_id.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(64)
        .collect();
    if safe.is_empty() { None } else { Some(root.join(safe)) }
}

fn entry_path(folder: &Path, endpoint: &str) -> PathBuf {
    folder.join(format!("{endpoint}.json"))
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn write(folder: &Path, endpoint: &str, data: &Value) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let body = json!({ "savedAt": now_ms(), "data": data });
    let tmp = folder.join(format!("{endpoint}.json.tmp"));
    std::fs::write(&tmp, serde_json::to_vec(&body)?)?;
    std::fs::rename(tmp, entry_path(folder, endpoint))
}

/// Returns the cached response with an `offline` marker so the UI can say the
/// numbers are from the last sync.
pub fn read(folder: &Path, endpoint: &str) -> Option<Value> {
    let bytes = std::fs::read(entry_path(folder, endpoint)).ok()?;
    let mut entry: Value = serde_json::from_slice(&bytes).ok()?;
    let saved_at = entry.get("savedAt")?.as_u64()?;
    let mut data = entry.get_mut("data")?.take();
    if let Some(object) = data.as_object_mut() {
        object.insert("offline".into(), json!({ "savedAt": saved_at }));
    }
    Some(data)
}

pub fn clear(folder: &Path) {
    let _ = std::fs::remove_dir_all(folder);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("aventas-cache-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn account_ids_cannot_escape_the_cache_root() {
        let root = Path::new("/cache");
        assert_eq!(account_folder(root, "../../etc"), Some(root.join("etc")));
        assert_eq!(account_folder(root, "..\\.."), None);
        assert_eq!(account_folder(root, "user_42-a"), Some(root.join("user_42-a")));
    }

    #[test]
    fn round_trip_marks_data_as_offline() {
        let folder = temp_root("roundtrip").join("u1");
        write(&folder, "matches", &json!({ "matches": [1, 2] })).unwrap();
        let cached = read(&folder, "matches").unwrap();
        assert_eq!(cached["matches"], json!([1, 2]));
        assert!(cached["offline"]["savedAt"].as_u64().unwrap() > 0);
        clear(&folder);
        assert!(read(&folder, "matches").is_none());
    }

    #[test]
    fn corrupt_entries_are_ignored() {
        let folder = temp_root("corrupt");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("profile.json"), b"not json").unwrap();
        assert!(read(&folder, "profile").is_none());
        clear(&folder);
    }
}
