//! Signed updates. A release publishes `latest.json`, naming the installer and
//! carrying its minisign signature. The signature's trusted comment must name
//! the advertised version, so an old signed installer cannot be replayed as new.

use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;

use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use thiserror::Error;

use crate::http::{MAX_JSON_BYTES, download_agent};

pub const MANIFEST_URL: &str = "https://github.com/Aventas-Org/Aventas-Companion/releases/latest/download/latest.json";
const DOWNLOAD_PREFIX: &str = "https://github.com/Aventas-Org/Aventas-Companion/releases/download/";
const MAX_INSTALLER_BYTES: u64 = 200 * 1024 * 1024;

/// Baked in by the release workflow. Builds without it cannot self-update.
pub const PUBLIC_KEY: Option<&str> = option_env!("AVENTAS_UPDATE_PUBLIC_KEY");

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UpdateError {
    #[error("Can't check for updates right now. Try again later.")]
    Unavailable,
    #[error("The update didn't pass its signature check, so it wasn't installed.")]
    Untrusted,
    #[error("The update couldn't be saved. Free up some disk space, then try again.")]
    Disk,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub version: Version,
    #[serde(default)]
    pub notes: String,
    pub url: String,
    pub signature: String,
}

/// True when this build can verify, and therefore install, updates.
pub fn enabled() -> bool {
    cfg!(windows) && PUBLIC_KEY.is_some_and(|k| !k.is_empty())
}

fn newer(body: &str, current: &str) -> Result<Option<Release>, UpdateError> {
    let release: Release = serde_json::from_str(body).map_err(|_| UpdateError::Unavailable)?;
    let current = Version::parse(current).map_err(|_| UpdateError::Unavailable)?;
    if release.version <= current {
        return Ok(None);
    }
    if !release.url.starts_with(DOWNLOAD_PREFIX) {
        return Err(UpdateError::Untrusted);
    }
    Ok(Some(release))
}

/// `Ok(None)` means this is the latest version, or nothing is released yet.
pub fn check() -> Result<Option<Release>, UpdateError> {
    let mut response = download_agent().get(MANIFEST_URL).call().map_err(|_| UpdateError::Unavailable)?;
    match response.status().as_u16() {
        200 => {}
        404 => return Ok(None),
        _ => return Err(UpdateError::Unavailable),
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_JSON_BYTES)
        .read_to_string()
        .map_err(|_| UpdateError::Unavailable)?;
    newer(&body, crate::VERSION)
}

fn verify(release: &Release, installer: &[u8], public_key: &str) -> Result<(), UpdateError> {
    let key = PublicKey::from_base64(public_key).map_err(|_| UpdateError::Untrusted)?;
    let signature = Signature::decode(&release.signature).map_err(|_| UpdateError::Untrusted)?;
    key.verify(installer, &signature, false).map_err(|_| UpdateError::Untrusted)?;
    // The trusted comment is covered by the signature just verified.
    let expected = format!("version:{}", release.version);
    if signature.trusted_comment().split_whitespace().any(|word| word == expected) {
        Ok(())
    } else {
        Err(UpdateError::Untrusted)
    }
}

/// Downloads and verifies the installer, returning its path. Nothing touches
/// the disk until the signature has been checked.
pub fn download(release: &Release) -> Result<PathBuf, UpdateError> {
    let key = PUBLIC_KEY.ok_or(UpdateError::Untrusted)?;
    let mut response = download_agent().get(&release.url).call().map_err(|_| UpdateError::Unavailable)?;
    if response.status().as_u16() != 200 {
        return Err(UpdateError::Unavailable);
    }
    let mut installer = Vec::new();
    response
        .body_mut()
        .with_config()
        .limit(MAX_INSTALLER_BYTES)
        .reader()
        .read_to_end(&mut installer)
        .map_err(|_| UpdateError::Unavailable)?;
    verify(release, &installer, key)?;

    let mut suffix = [0u8; 8];
    getrandom::fill(&mut suffix).map_err(|_| UpdateError::Disk)?;
    let dir = std::env::temp_dir().join(format!("aventas-update-{:016x}", u64::from_ne_bytes(suffix)));
    fs::create_dir(&dir).map_err(|_| UpdateError::Disk)?;
    let path = dir.join(format!("AventasCompanionSetup-{}.exe", release.version));
    let mut file = fs::File::create_new(&path).map_err(|_| UpdateError::Disk)?;
    file.write_all(&installer).and_then(|()| file.sync_all()).map_err(|_| UpdateError::Disk)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Throwaway key generated for these fixtures; it signs nothing real.
    const KEY: &str = include_str!("../fixtures/update/test.pub.txt");
    const INSTALLER: &[u8] = include_bytes!("../fixtures/update/installer.bin");
    const SIGNATURE: &str = include_str!("../fixtures/update/installer.bin.minisig");

    fn release(version: &str) -> Release {
        Release {
            version: Version::parse(version).unwrap(),
            notes: String::new(),
            url: format!("{DOWNLOAD_PREFIX}v{version}/setup.exe"),
            signature: SIGNATURE.into(),
        }
    }

    #[test]
    fn verifies_signature_and_version_binding() {
        let key = KEY.trim();
        assert_eq!(verify(&release("9.9.9"), INSTALLER, key), Ok(()));
        assert_eq!(verify(&release("9.9.10"), INSTALLER, key), Err(UpdateError::Untrusted));
        assert_eq!(verify(&release("9.9.9"), b"tampered", key), Err(UpdateError::Untrusted));
        let other = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
        assert_eq!(verify(&release("9.9.9"), INSTALLER, other), Err(UpdateError::Untrusted));
    }

    #[test]
    fn offers_only_newer_releases_from_this_repository() {
        let manifest = |version: &str, url: &str| format!(r#"{{"version":"{version}","url":"{url}","signature":"s"}}"#);
        let good = format!("{DOWNLOAD_PREFIX}v2/s.exe");
        assert!(newer(&manifest("0.2.0", &good), "0.1.0").unwrap().is_some());
        assert!(newer(&manifest("0.1.0", &good), "0.1.0").unwrap().is_none());
        assert!(newer(&manifest("0.0.9", &good), "0.1.0").unwrap().is_none());
        assert_eq!(newer(&manifest("0.2.0", "https://evil.test/s.exe"), "0.1.0").unwrap_err(), UpdateError::Untrusted);
        assert_eq!(newer("<html>", "0.1.0").unwrap_err(), UpdateError::Unavailable);
    }
}
