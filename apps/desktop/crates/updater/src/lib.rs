//! Finding out that a newer Silentium was released, downloading it and
//! putting it in place of the one that runs. No UI, no GPUI: the app asks, and
//! shows what comes back.
//!
//! - `version`: reading and comparing versions
//! - `release`: what GitHub says about the latest release, and which file of
//!   it is for this machine
//! - `download`: fetching that file, and checking it against the release's
//!   `SHA256SUMS.txt`
//! - `install`: unpacking it and replacing the running app (macOS and Windows)
//!
//! The only request made without being asked to is a single `GET` of the
//! latest release of the repository, which the settings can turn off. Nothing
//! about the user or the machine is sent but the version, in the user agent.

pub mod download;
pub mod install;
pub mod release;
pub mod signature;
pub mod version;

use std::fmt;

pub use release::{Asset, Release, check};
pub use version::Version;

/// The GitHub repository releases are published to.
pub const REPOSITORY: &str = "viincnt/Silentium";

/// What went wrong, in words the settings screen can show.
#[derive(Debug)]
pub enum Error {
    /// The network, or GitHub, did not answer as expected.
    Network(String),
    /// What came back could not be understood.
    Unreadable(String),
    /// The release has no file for this system.
    NoBuild,
    /// The download does not match its checksum.
    Checksum,
    /// The checksums are not signed by the key of the app, or not signed.
    Signature,
    /// The app is not installed in a place it can replace itself.
    NotInstalled,
    /// Unpacking or replacing failed.
    Install(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(e) => write!(f, "could not reach GitHub ({e})"),
            Self::Unreadable(e) => write!(f, "GitHub answered something unexpected ({e})"),
            Self::NoBuild => write!(f, "this release has no build for this system"),
            Self::Checksum => write!(f, "the download is damaged (its checksum does not match)"),
            Self::Signature => write!(
                f,
                "this release is not signed by Silentium, so it was not installed"
            ),
            Self::NotInstalled => write!(
                f,
                "this copy is not an installed app, so it cannot replace itself"
            ),
            Self::Install(e) => write!(f, "could not install the update ({e})"),
        }
    }
}

impl std::error::Error for Error {}

/// The system this build runs on, as releases name their files.
pub fn platform() -> (&'static str, &'static str) {
    (std::env::consts::OS, std::env::consts::ARCH)
}

#[cfg(test)]
mod tests;
