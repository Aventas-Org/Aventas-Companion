//! Updates from this repository's GitHub releases. A release publishes
//! `latest.json`, naming the installer and its SHA-256, and both only ever come
//! from GitHub over HTTPS. Whoever can publish a release here can therefore
//! update every copy.
//!
//! A build made with a public key asks for more: a minisign signature whose
//! trusted comment names the version, so an old signed installer cannot be
//! replayed as new.

use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;

use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::http::{MAX_JSON_BYTES, download_agent};

pub const MANIFEST_URL: &str = "https://github.com/Aventas-Org/Aventas-Companion/releases/latest/download/latest.json";
const DOWNLOAD_PREFIX: &str = "https://github.com/Aventas-Org/Aventas-Companion/releases/download/";
const MAX_INSTALLER_BYTES: u64 = 200 * 1024 * 1024;

const INSTALLER: &str = "AventasCompanionSetup.exe";

/// Baked in by the release workflow where a signing key has been set up.
const PUBLIC_KEY: Option<&str> = option_env!("AVENTAS_UPDATE_PUBLIC_KEY");

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UpdateError {
    #[error("Can't reach the update right now. Check your internet connection, then try again.")]
    Unavailable,
    #[error("The download didn't match the published update, so it wasn't installed.")]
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
    /// Of the installer, in hexadecimal.
    pub sha256: String,
    #[serde(default)]
    pub signature: Option<String>,
}

/// True in the builds players install.
pub fn enabled() -> bool {
    cfg!(windows) && !cfg!(debug_assertions)
}

fn public_key() -> Option<&'static str> {
    PUBLIC_KEY.filter(|key| !key.is_empty())
}

fn newer(body: &str, current: &str) -> Result<Option<Release>, UpdateError> {
    let release: Release = serde_json::from_str(body).map_err(|_| UpdateError::Unavailable)?;
    let current = Version::parse(current).map_err(|_| UpdateError::Unavailable)?;
    if release.version <= current {
        return Ok(None);
    }
    // The address holds the version, so an old release can't pose as new.
    if release.url != format!("{DOWNLOAD_PREFIX}v{}/{INSTALLER}", release.version) {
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

fn verify(release: &Release, installer: &[u8], public_key: Option<&str>) -> Result<(), UpdateError> {
    let digest: String = Sha256::digest(installer).iter().map(|byte| format!("{byte:02x}")).collect();
    if !digest.eq_ignore_ascii_case(&release.sha256) {
        return Err(UpdateError::Untrusted);
    }
    let Some(public_key) = public_key else { return Ok(()) };
    let key = PublicKey::from_base64(public_key).map_err(|_| UpdateError::Untrusted)?;
    let signature =
        Signature::decode(release.signature.as_deref().unwrap_or_default()).map_err(|_| UpdateError::Untrusted)?;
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
/// the disk until it has been checked.
pub fn download(release: &Release) -> Result<PathBuf, UpdateError> {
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
    verify(release, &installer, public_key())?;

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
    const FILE: &[u8] = include_bytes!("../fixtures/update/installer.bin");
    const SIGNATURE: &str = include_str!("../fixtures/update/installer.bin.minisig");

    fn release(version: &str) -> Release {
        Release {
            version: Version::parse(version).unwrap(),
            notes: String::new(),
            url: format!("{DOWNLOAD_PREFIX}v{version}/{INSTALLER}"),
            sha256: Sha256::digest(FILE).iter().map(|byte| format!("{byte:02x}")).collect(),
            signature: Some(SIGNATURE.into()),
        }
    }

    #[test]
    fn verifies_signature_and_version_binding() {
        let key = Some(KEY.trim());
        assert_eq!(verify(&release("9.9.9"), FILE, key), Ok(()));
        assert_eq!(verify(&release("9.9.10"), FILE, key), Err(UpdateError::Untrusted));
        assert_eq!(verify(&release("9.9.9"), b"tampered", key), Err(UpdateError::Untrusted));
        let other = Some("RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3");
        assert_eq!(verify(&release("9.9.9"), FILE, other), Err(UpdateError::Untrusted));
        let unsigned = Release { signature: None, ..release("9.9.9") };
        assert_eq!(verify(&unsigned, FILE, key), Err(UpdateError::Untrusted));
        assert_eq!(verify(&unsigned, FILE, None), Ok(()));
        assert_eq!(verify(&unsigned, b"tampered", None), Err(UpdateError::Untrusted));
    }

    /// Serves `body` once, the way a release download arrives.
    fn serve(body: &'static [u8]) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/setup.exe", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 4096]).unwrap();
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(body)).unwrap();
        });
        url
    }

    #[test]
    fn downloads_the_published_installer_and_nothing_else() {
        let path = download(&Release { url: serve(FILE), ..release("9.9.9") }).unwrap();
        assert_eq!(fs::read(&path).unwrap(), FILE);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
        let swapped = Release { url: serve(b"something else"), ..release("9.9.9") };
        assert_eq!(download(&swapped), Err(UpdateError::Untrusted));
    }

    #[test]
    fn offers_only_newer_releases_from_this_repository() {
        let manifest = |version: &str, url: &str| format!(r#"{{"version":"{version}","url":"{url}","sha256":"0"}}"#);
        let good = format!("{DOWNLOAD_PREFIX}v0.2.0/{INSTALLER}");
        assert!(newer(&manifest("0.2.0", &good), "0.1.0").unwrap().is_some());
        assert!(newer(&manifest("0.1.0", &good), "0.1.0").unwrap().is_none());
        assert!(newer(&manifest("0.0.9", &good), "0.1.0").unwrap().is_none());
        assert_eq!(newer(&manifest("0.2.0", "https://evil.test/s.exe"), "0.1.0").unwrap_err(), UpdateError::Untrusted);
        assert_eq!(newer(&manifest("0.3.0", &good), "0.1.0").unwrap_err(), UpdateError::Untrusted);
        assert_eq!(newer("<html>", "0.1.0").unwrap_err(), UpdateError::Unavailable);
    }
}
