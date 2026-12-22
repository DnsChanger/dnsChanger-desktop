//! Fetching a newer release from the same place the 2.3.x updater read.

use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use dnsc_core::update::{Release, parse};
use sha2::{Digest, Sha512};

pub const FEED: &str = "https://github.com/DnsChanger/dnsChanger-desktop/releases/latest/download";

const LARGEST_INSTALLER: u64 = 500 * 1024 * 1024;

/// Reads the release file `name` and picks the installer ending in `extension`.
pub fn latest(feed: &str, name: &str, extension: &str) -> Result<Release, String> {
    let text = crate::http::get_text(&format!("{feed}/{name}"))?;

    parse(&text, extension).ok_or_else(|| "the release file could not be read".into())
}

/// Saves the installer in `folder`, only if it is exactly what the release describes.
pub fn download(feed: &str, release: &Release, folder: &Path) -> Result<PathBuf, String> {
    if release.size > LARGEST_INSTALLER {
        return Err("the installer is implausibly large".into());
    }

    let bytes = reqwest::blocking::Client::builder()
        // Slow connections are common; the installer is a few megabytes.
        .timeout(Duration::from_secs(20 * 60))
        .build()
        .and_then(|client| client.get(format!("{feed}/{}", release.file)).send())
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::bytes)
        .map_err(|error| error.to_string())?;

    if bytes.len() as u64 != release.size
        || STANDARD.encode(Sha512::digest(&bytes)) != release.sha512
    {
        return Err("the downloaded installer does not match the release".into());
    }

    std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;

    let path = folder.join(&release.file);
    std::fs::write(&path, &bytes).map_err(|error| error.to_string())?;

    Ok(path)
}

/// A number from 0 to 99 that stays with this install, for staged releases.
pub fn bucket(folder: &Path) -> u8 {
    let file = folder.join("update-bucket");
    let saved = std::fs::read_to_string(&file)
        .ok()
        .and_then(|text| text.trim().parse::<u8>().ok())
        .filter(|bucket| *bucket < 100);

    saved.unwrap_or_else(|| {
        // Spread is all that matters, and the clock's low digits give it.
        let bucket = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |now| (now.subsec_nanos() / 100 % 100) as u8);

        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(&file, bucket.to_string());

        bucket
    })
}
