//! The latest release, from GitHub's API, and the file of it for this system.

use std::time::Duration;

use serde::Deserialize;

use crate::{Error, REPOSITORY, platform, version::Version};

/// A file attached to a release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

/// A release newer than the running app, with the file to install it from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub tag: String,
    /// The release notes, as written on GitHub (Markdown).
    pub notes: String,
    /// Its page on GitHub.
    pub page: String,
    pub asset: Asset,
    /// The file of checksums published with it, when there is one.
    pub checksums: Option<Asset>,
    /// The signature of the file of checksums, when there is one.
    pub signature: Option<Asset>,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// The name a release gives its file for a system: `Silentium-1.0.0-macos-aarch64.zip`.
pub fn asset_name(version: &Version, os: &str, arch: &str) -> String {
    format!("Silentium-{version}-{os}-{arch}.zip")
}

/// The name of the file of checksums.
pub const CHECKSUMS: &str = "SHA256SUMS.txt";

/// Reads GitHub's answer, and returns the release when it is a later one than
/// `current` and has a file for `os` and `arch`.
pub fn parse(json: &str, current: &str, os: &str, arch: &str) -> Result<Option<Release>, Error> {
    let api: ApiRelease =
        serde_json::from_str(json).map_err(|e| Error::Unreadable(e.to_string()))?;
    if api.draft || api.prerelease {
        return Ok(None);
    }
    let Some(version) = Version::parse(&api.tag_name) else {
        return Err(Error::Unreadable(format!("tag {}", api.tag_name)));
    };
    let Some(running) = Version::parse(current) else {
        return Err(Error::Unreadable(format!("version {current}")));
    };
    if version <= running {
        return Ok(None);
    }
    let wanted = asset_name(&version, os, arch);
    let find = |name: &str| {
        api.assets.iter().find(|a| a.name == name).map(|a| Asset {
            name: a.name.clone(),
            url: a.browser_download_url.clone(),
            size: a.size,
        })
    };
    let asset = find(&wanted).ok_or(Error::NoBuild)?;
    Ok(Some(Release {
        version,
        tag: api.tag_name.clone(),
        notes: api.body.clone().unwrap_or_default(),
        page: api.html_url.clone(),
        asset,
        checksums: find(CHECKSUMS),
        signature: find(crate::signature::SIGNATURE),
    }))
}

pub(crate) fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent(concat!("silentium/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

/// Asks GitHub for the latest release. `Ok(None)` means `current` is the
/// latest.
pub fn check(current: &str) -> Result<Option<Release>, Error> {
    let url = format!("https://api.github.com/repos/{REPOSITORY}/releases/latest");
    let mut response = agent()
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| Error::Network(e.to_string()))?;
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|e| Error::Network(e.to_string()))?;
    let (os, arch) = platform();
    parse(&text, current, os, arch)
}
