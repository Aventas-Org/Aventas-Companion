//! Agent, map and rank pictures from valorant-api.com, the community index the
//! Aventas website also uses. Fetched when first needed and kept on disk, so
//! new agents and maps appear without an app update. No account data is sent.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{fs, io};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::http::api_agent;

const INDEX: &str = "https://valorant-api.com/v1/";
/// Pictures are only ever fetched from here, whatever the index says.
const MEDIA: &str = "https://media.valorant-api.com/";
const INDEX_AGE: Duration = Duration::from_secs(7 * 24 * 3600);
const MAX_INDEX_BYTES: u64 = 8 * 1024 * 1024;
const MAX_PICTURE_BYTES: u64 = 12 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentArt {
    pub role: String,
    pub icon: String,
    pub portrait: String,
    /// The agent's two signature colours, as RGB.
    pub colors: [[u8; 3]; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapArt {
    /// Wide strip, 456 by 100.
    pub strip: String,
    pub splash: String,
}

/// Where each picture lives, by name. Lookups ignore case and punctuation, so
/// "KAY/O" and "KAYO" are the same agent.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Index {
    agents: BTreeMap<String, AgentArt>,
    maps: BTreeMap<String, MapArt>,
    ranks: BTreeMap<String, String>,
}

fn key(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

#[derive(Deserialize)]
struct Envelope<T> {
    data: Vec<T>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAgent {
    display_name: String,
    display_icon: Option<String>,
    full_portrait: Option<String>,
    #[serde(default)]
    background_gradient_colors: Vec<String>,
    role: Option<RawRole>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRole {
    display_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawMap {
    display_name: String,
    list_view_icon: Option<String>,
    splash: Option<String>,
}

#[derive(Deserialize)]
struct RawSeason {
    tiers: Vec<RawTier>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTier {
    tier_name: String,
    large_icon: Option<String>,
}

fn color(hex: Option<&String>) -> [u8; 3] {
    let value = hex.and_then(|h| u32::from_str_radix(h.get(..6)?, 16).ok()).unwrap_or(0x0F_20_2C);
    let [_, r, g, b] = value.to_be_bytes();
    [r, g, b]
}

impl Index {
    pub fn agent(&self, name: &str) -> Option<&AgentArt> {
        self.agents.get(&key(name))
    }

    pub fn map(&self, name: &str) -> Option<&MapArt> {
        self.maps.get(&key(name))
    }

    /// The emblem for a rank label such as "Diamond 2".
    pub fn rank(&self, label: &str) -> Option<&str> {
        self.ranks.get(&key(label)).map(String::as_str)
    }

    fn parse(agents: &[u8], maps: &[u8], ranks: &[u8]) -> serde_json::Result<Self> {
        fn rows<T: DeserializeOwned>(body: &[u8]) -> serde_json::Result<Vec<T>> {
            Ok(serde_json::from_slice::<Envelope<T>>(body)?.data)
        }
        let agents = rows::<RawAgent>(agents)?.into_iter().filter_map(|a| {
            let colors = [color(a.background_gradient_colors.first()), color(a.background_gradient_colors.get(2))];
            let role = a.role.map(|r| r.display_name).unwrap_or_default();
            Some((key(&a.display_name), AgentArt { role, icon: a.display_icon?, portrait: a.full_portrait?, colors }))
        });
        let maps = rows::<RawMap>(maps)?
            .into_iter()
            .filter_map(|m| Some((key(&m.display_name), MapArt { strip: m.list_view_icon?, splash: m.splash? })));
        // Seasons are oldest first; only the current emblems are wanted.
        let ranks = rows::<RawSeason>(ranks)?.pop().map(|s| s.tiers).unwrap_or_default();
        let ranks = ranks.into_iter().filter_map(|t| Some((key(&t.tier_name), t.large_icon?)));
        Ok(Self { agents: agents.collect(), maps: maps.collect(), ranks: ranks.collect() })
    }
}

/// Downloads art and remembers it in `dir`. Every method blocks.
pub struct Store {
    dir: PathBuf,
    agent: ureq::Agent,
}

pub fn default_dir() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".cache")
    };
    Some(base.join("Aventas Companion").join("art"))
}

/// Writes beside the target and renames. The thread id keeps two workers
/// saving the same picture out of each other's way.
fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension(format!("{:?}.tmp", std::thread::current().id()).replace(['(', ')'], ""));
    fs::write(&temporary, bytes)?;
    fs::rename(temporary, path)
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, agent: api_agent() }
    }

    fn get(&self, url: &str, limit: u64) -> Option<Vec<u8>> {
        let mut response = self.agent.get(url).call().ok()?;
        if response.status().as_u16() != 200 {
            return None;
        }
        response.body_mut().with_config().limit(limit).read_to_vec().ok()
    }

    fn saved_index(&self) -> Option<Index> {
        let read = |name: &str| fs::read(self.dir.join(name)).ok();
        Index::parse(&read("agents.json")?, &read("maps.json")?, &read("ranks.json")?).ok()
    }

    /// The index, from disk while it is fresh. An old copy beats none.
    pub fn index(&self) -> Option<Index> {
        let age = fs::metadata(self.dir.join("ranks.json"))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| SystemTime::now().duration_since(t).ok());
        if age.is_some_and(|age| age < INDEX_AGE)
            && let Some(index) = self.saved_index()
        {
            return Some(index);
        }
        self.download_index().or_else(|| self.saved_index())
    }

    fn download_index(&self) -> Option<Index> {
        let get = |path: &str| self.get(&format!("{INDEX}{path}"), MAX_INDEX_BYTES);
        let (agents, maps, ranks) = (get("agents?isPlayableCharacter=true")?, get("maps")?, get("competitivetiers")?);
        let index = Index::parse(&agents, &maps, &ranks).ok()?;
        // A full disk only costs the cache. "ranks" goes last: its age is the
        // age of the set.
        for (name, body) in [("agents.json", &agents), ("maps.json", &maps), ("ranks.json", &ranks)] {
            if write(&self.dir.join(name), body).is_err() {
                break;
            }
        }
        Some(index)
    }

    /// A picture after `prepare`, which only runs on a download. `variant`
    /// names what `prepare` does, so each result is kept separately.
    pub fn picture(
        &self,
        url: &str,
        variant: &str,
        prepare: impl FnOnce(Vec<u8>) -> Option<Vec<u8>>,
    ) -> Option<Vec<u8>> {
        if !url.starts_with(MEDIA) {
            return None;
        }
        let name: String = Sha256::digest(format!("{variant}\n{url}")).iter().map(|b| format!("{b:02x}")).collect();
        let path = self.dir.join(name).with_extension("png");
        if let Ok(bytes) = fs::read(&path) {
            return Some(bytes);
        }
        let bytes = prepare(self.get(url, MAX_PICTURE_BYTES)?)?;
        let _ = write(&path, &bytes);
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AGENTS: &[u8] = br#"{"data":[
        {"displayName":"KAY/O","displayIcon":"i","fullPortrait":"p","backgroundGradientColors":["371c5cff","0f1923ff","3a2656ff"],"role":{"displayName":"Initiator"}},
        {"displayName":"Unfinished","displayIcon":null,"fullPortrait":null,"role":null}]}"#;
    const MAPS: &[u8] = br#"{"data":[{"displayName":"Bind","listViewIcon":"s","splash":"w"}]}"#;
    const RANKS: &[u8] = br#"{"data":[
        {"tiers":[{"tierName":"DIAMOND 2","largeIcon":"old"}]},
        {"tiers":[{"tierName":"Unused1","largeIcon":null},{"tierName":"DIAMOND 2","largeIcon":"new"},{"tierName":"RADIANT","largeIcon":"r"}]}]}"#;

    #[test]
    fn finds_art_by_loose_name() {
        let index = Index::parse(AGENTS, MAPS, RANKS).unwrap();
        let agent = index.agent("Kayo").unwrap();
        assert_eq!((agent.role.as_str(), agent.colors), ("Initiator", [[0x37, 0x1c, 0x5c], [0x3a, 0x26, 0x56]]));
        assert_eq!(index.map("bind").unwrap().splash, "w");
        assert_eq!((index.rank("Diamond 2"), index.rank("Radiant")), (Some("new"), Some("r")));
        assert!(index.agent("Unfinished").is_none() && index.rank("Unused 1").is_none());
        assert!(Index::parse(b"{}", MAPS, RANKS).is_err());
    }

    #[test]
    fn reads_saved_pictures_and_refuses_other_hosts() {
        let dir = std::env::temp_dir().join(format!("aventas-art-{}", std::process::id()));
        let store = Store::new(dir.clone());
        let name: String = Sha256::digest(format!("v\n{MEDIA}a.png")).iter().map(|b| format!("{b:02x}")).collect();
        write(&dir.join(name).with_extension("png"), b"saved").unwrap();
        assert_eq!(store.picture(&format!("{MEDIA}a.png"), "v", |_| None).as_deref(), Some(&b"saved"[..]));
        for url in [
            "https://example.test/a.png",
            "http://media.valorant-api.com/a.png",
            "https://media.valorant-api.com.evil.test/a",
        ] {
            assert_eq!(store.picture(url, "v", Some), None);
        }
        for (name, body) in [("agents.json", AGENTS), ("maps.json", MAPS), ("ranks.json", RANKS)] {
            write(&dir.join(name), body).unwrap();
        }
        assert!(store.index().unwrap().map("Bind").is_some());
        fs::remove_dir_all(dir).unwrap();
    }
}
