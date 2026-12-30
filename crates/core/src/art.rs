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
use crate::plan::{ATTACKER_SPAWN, DEFENDER_SPAWN, MapPlan, Place};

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
    pub abilities: Vec<AbilityArt>,
}

/// Which key an ability is on, by the names Riot's match data uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Slot {
    Grenade,
    Ability1,
    Ability2,
    Ultimate,
    #[serde(other)]
    Passive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbilityArt {
    pub slot: Slot,
    pub name: String,
    pub icon: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapArt {
    /// Wide strip, 456 by 100.
    pub strip: String,
    pub splash: String,
    /// Seen from above, for maps that rounds are played on.
    pub plan: Option<MapPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeaponArt {
    /// How the kill feed draws it.
    pub icon: String,
    pub picture: String,
    /// "Rifles" and so on; empty for the knife.
    pub class: String,
}

/// Where each picture lives, by name. Lookups ignore case and punctuation, so
/// "KAY/O" and "KAYO" are the same agent.
#[derive(Debug, Default, PartialEq)]
pub struct Index {
    agents: BTreeMap<String, AgentArt>,
    maps: BTreeMap<String, MapArt>,
    ranks: BTreeMap<String, String>,
    weapons: BTreeMap<String, WeaponArt>,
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
    #[serde(default)]
    abilities: Vec<RawAbility>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAbility {
    slot: Slot,
    display_name: String,
    display_icon: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawWeapon {
    display_name: String,
    kill_stream_icon: Option<String>,
    display_icon: Option<String>,
    shop_data: Option<RawShop>,
}

#[derive(Deserialize)]
struct RawShop {
    #[serde(default)]
    category: String,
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
    display_icon: Option<String>,
    #[serde(default)]
    x_multiplier: f64,
    #[serde(default)]
    y_multiplier: f64,
    #[serde(default)]
    x_scalar_to_add: f64,
    #[serde(default)]
    y_scalar_to_add: f64,
    callouts: Option<Vec<RawCallout>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCallout {
    region_name: String,
    super_region_name: String,
    location: RawPoint,
}

#[derive(Deserialize)]
struct RawPoint {
    x: f64,
    y: f64,
}

impl RawMap {
    /// Maps for other modes have a picture but no scale.
    fn plan(&mut self) -> Option<MapPlan> {
        let picture = self.display_icon.take().filter(|_| self.x_multiplier != 0.0 && self.y_multiplier != 0.0)?;
        let scale = [self.x_multiplier, self.y_multiplier];
        let shift = [self.x_scalar_to_add, self.y_scalar_to_add];
        let mut plan = MapPlan { picture, scale, shift, places: vec![] };
        let callouts = self.callouts.take().unwrap_or_default();
        let place = |c: RawCallout| {
            let name = match c.super_region_name.as_str() {
                "Attacker Side" if c.region_name == "Spawn" => ATTACKER_SPAWN.to_owned(),
                "Defender Side" if c.region_name == "Spawn" => DEFENDER_SPAWN.to_owned(),
                area => format!("{area} {}", c.region_name),
            };
            // The index puts this one far outside the map.
            let wrong = self.display_name == "Sunset" && name == ATTACKER_SPAWN;
            Place { at: if wrong { [0.49, 0.93] } else { plan.locate(c.location.x, c.location.y) }, name }
        };
        plan.places = callouts.into_iter().map(place).collect();
        Some(plan)
    }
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

    pub fn weapon(&self, name: &str) -> Option<&WeaponArt> {
        self.weapons.get(&key(name))
    }

    pub fn parse(agents: &[u8], maps: &[u8], ranks: &[u8], weapons: &[u8]) -> serde_json::Result<Self> {
        fn rows<T: DeserializeOwned>(body: &[u8]) -> serde_json::Result<Vec<T>> {
            Ok(serde_json::from_slice::<Envelope<T>>(body)?.data)
        }
        let agents = rows::<RawAgent>(agents)?.into_iter().filter_map(|a| {
            let colors = [color(a.background_gradient_colors.first()), color(a.background_gradient_colors.get(2))];
            let role = a.role.map(|r| r.display_name).unwrap_or_default();
            let ability =
                |a: RawAbility| Some(AbilityArt { slot: a.slot, name: a.display_name, icon: a.display_icon? });
            let abilities = a.abilities.into_iter().filter_map(ability).collect();
            let (icon, portrait) = (a.display_icon?, a.full_portrait?);
            Some((key(&a.display_name), AgentArt { role, icon, portrait, colors, abilities }))
        });
        let maps = rows::<RawMap>(maps)?.into_iter().filter_map(|mut m| {
            let plan = m.plan();
            Some((key(&m.display_name), MapArt { strip: m.list_view_icon?, splash: m.splash?, plan }))
        });
        let weapons = rows::<RawWeapon>(weapons)?.into_iter();
        let weapons = weapons.filter_map(|w| {
            let class = w.shop_data.map(|s| s.category).unwrap_or_default();
            Some((key(&w.display_name), WeaponArt { icon: w.kill_stream_icon?, picture: w.display_icon?, class }))
        });
        let weapons = weapons.collect();
        // Seasons are oldest first; only the current emblems are wanted.
        let ranks = rows::<RawSeason>(ranks)?.pop().map(|s| s.tiers).unwrap_or_default();
        let ranks = ranks.into_iter().filter_map(|t| Some((key(&t.tier_name), t.large_icon?)));
        Ok(Self { agents: agents.collect(), maps: maps.collect(), ranks: ranks.collect(), weapons })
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
        let weapons = read("weapons.json")?;
        Index::parse(&read("agents.json")?, &read("maps.json")?, &read("ranks.json")?, &weapons).ok()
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
        let weapons = get("weapons")?;
        let index = Index::parse(&agents, &maps, &ranks, &weapons).ok()?;
        // A full disk only costs the cache. "ranks" goes last: its age is the
        // age of the set.
        for (name, body) in
            [("agents.json", &agents), ("maps.json", &maps), ("weapons.json", &weapons), ("ranks.json", &ranks)]
        {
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
        {"displayName":"KAY/O","displayIcon":"i","fullPortrait":"p","backgroundGradientColors":["371c5cff","0f1923ff","3a2656ff"],"role":{"displayName":"Initiator"},
         "abilities":[{"slot":"Grenade","displayName":"FRAG/ment","displayIcon":"f"},{"slot":"Passive","displayName":"None","displayIcon":null}]},
        {"displayName":"Unfinished","displayIcon":null,"fullPortrait":null,"role":null}]}"#;
    const MAPS: &[u8] = br#"{"data":[
        {"displayName":"Bind","listViewIcon":"s","splash":"w","displayIcon":"d","xMultiplier":0.5,"yMultiplier":-0.5,"xScalarToAdd":0,"yScalarToAdd":1,
         "callouts":[{"superRegionName":"Attacker Side","regionName":"Spawn","location":{"x":1,"y":0.5}}]},
        {"displayName":"Glitch","listViewIcon":"s","splash":"w","displayIcon":"d","xMultiplier":0,"yMultiplier":0,"callouts":null}]}"#;
    const WEAPONS: &[u8] = br#"{"data":[{"displayName":"Vandal","killStreamIcon":"v","displayIcon":"d","shopData":{"category":"Rifles"}}]}"#;
    const RANKS: &[u8] = br#"{"data":[
        {"tiers":[{"tierName":"DIAMOND 2","largeIcon":"old"}]},
        {"tiers":[{"tierName":"Unused1","largeIcon":null},{"tierName":"DIAMOND 2","largeIcon":"new"},{"tierName":"RADIANT","largeIcon":"r"}]}]}"#;

    #[test]
    fn finds_art_by_loose_name() {
        let index = Index::parse(AGENTS, MAPS, RANKS, WEAPONS).unwrap();
        let agent = index.agent("Kayo").unwrap();
        assert_eq!((agent.role.as_str(), agent.colors), ("Initiator", [[0x37, 0x1c, 0x5c], [0x3a, 0x26, 0x56]]));
        assert_eq!((agent.abilities.len(), agent.abilities[0].slot), (1, Slot::Grenade));
        assert_eq!(index.map("bind").unwrap().splash, "w");
        assert_eq!(index.map("Bind").unwrap().plan.as_ref().unwrap().place(ATTACKER_SPAWN), Some([0.25, 0.5]));
        assert!(index.map("Glitch").unwrap().plan.is_none(), "no rounds are played there");
        let vandal = index.weapon("vandal").unwrap();
        assert_eq!((vandal.icon.as_str(), vandal.class.as_str()), ("v", "Rifles"));
        assert_eq!((index.rank("Diamond 2"), index.rank("Radiant")), (Some("new"), Some("r")));
        assert!(index.agent("Unfinished").is_none() && index.rank("Unused 1").is_none());
        assert!(Index::parse(b"{}", MAPS, RANKS, WEAPONS).is_err());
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
        for (name, body) in
            [("agents.json", AGENTS), ("maps.json", MAPS), ("weapons.json", WEAPONS), ("ranks.json", RANKS)]
        {
            write(&dir.join(name), body).unwrap();
        }
        assert!(store.index().unwrap().map("Bind").is_some());
        fs::remove_dir_all(dir).unwrap();
    }
}
