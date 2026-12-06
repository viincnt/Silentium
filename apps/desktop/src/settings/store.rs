//! Where the user's files live, and writing them without ever leaving one
//! half written.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// `$SILENTIUM_CONFIG_DIR`, else `$XDG_CONFIG_HOME/silentium`, else
/// `~/.config/silentium`.
pub fn config_dir() -> PathBuf {
    resolve(
        std::env::var_os("SILENTIUM_CONFIG_DIR"),
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::home_dir(),
    )
}

fn resolve(
    own: Option<std::ffi::OsString>,
    xdg: Option<std::ffi::OsString>,
    home: Option<PathBuf>,
) -> PathBuf {
    let set = |v: Option<std::ffi::OsString>| v.filter(|v| !v.is_empty()).map(PathBuf::from);
    set(own)
        .or_else(|| set(xdg).map(|dir| dir.join("silentium")))
        .or_else(|| home.map(|home| home.join(".config").join("silentium")))
        .unwrap_or_else(|| PathBuf::from(".silentium"))
}

/// Writes to a temporary file and renames it over `path`, so a crash in the
/// middle leaves the old file, not a broken one.
pub fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests;
