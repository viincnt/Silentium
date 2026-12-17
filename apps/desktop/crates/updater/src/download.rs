//! Fetching the file of a release, and checking it is the one that was
//! published.

use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use sha2::{Digest, Sha256};

use crate::{
    Error,
    release::{Asset, Release, agent},
    signature,
};

/// The checksum `name` has in a `SHA256SUMS.txt` (`<hex>  <name>` per line).
pub fn checksum_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, file) = line.trim().split_once(char::is_whitespace)?;
        let file = file.trim().trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    })
}

pub fn sha256_hex(path: &Path) -> std::io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn io(e: impl std::fmt::Display) -> Error {
    Error::Install(e.to_string())
}

/// Downloads the file of `release` into `dir`, counting the bytes received in
/// `received` as they come, and returns its path. The file of checksums must
/// be signed by the key of the app, and the download must match the checksum
/// in it; a release that is not signed, or has no checksums, is refused.
pub fn fetch(release: &Release, dir: &Path, received: &AtomicU64) -> Result<PathBuf, Error> {
    let sums = release.checksums.as_ref().ok_or(Error::Checksum)?;
    let signature = release.signature.as_ref().ok_or(Error::Signature)?;
    let text = read(&sums.url)?;
    if !signature::verify(
        text.as_bytes(),
        &read(&signature.url)?,
        signature::PUBLIC_KEY,
    ) {
        return Err(Error::Signature);
    }
    let expected = checksum_for(&text, &release.asset.name).ok_or(Error::Checksum)?;

    fs::create_dir_all(dir).map_err(io)?;
    let path = dir.join(&release.asset.name);
    save(&release.asset, &path, received)?;
    if sha256_hex(&path).map_err(io)? != expected {
        let _ = fs::remove_file(&path);
        return Err(Error::Checksum);
    }
    Ok(path)
}

/// A small text file of a release.
fn read(url: &str) -> Result<String, Error> {
    let mut response = agent()
        .get(url)
        .call()
        .map_err(|e| Error::Network(e.to_string()))?;
    response
        .body_mut()
        .read_to_string()
        .map_err(|e| Error::Network(e.to_string()))
}

fn save(asset: &Asset, path: &Path, received: &AtomicU64) -> Result<(), Error> {
    received.store(0, Ordering::Relaxed);
    let mut response = agent()
        .get(&asset.url)
        .call()
        .map_err(|e| Error::Network(e.to_string()))?;
    let mut reader = response.body_mut().as_reader();
    let mut file = fs::File::create(path).map_err(io)?;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| Error::Network(e.to_string()))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(io)?;
        received.fetch_add(n as u64, Ordering::Relaxed);
    }
    file.flush().map_err(io)
}
