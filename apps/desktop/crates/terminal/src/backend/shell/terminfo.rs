//! A terminfo entry whose `clear` really clears.
//!
//! Stock `xterm-256color` clears with `ESC[H ESC[2J`, and `clear` adds
//! `ESC[3J` *before* that. The emulator scrolls the screen into the history on
//! `ESC[2J`, so the old output ends up above instead of gone. Putting
//! `ESC[3J` last wipes the history after that scroll. The entry is built from
//! the system's own with `infocmp`/`tic` and cached; if either is missing the
//! shell simply keeps the system entry.

use std::{
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

const STOCK: &str = r"clear=\E[H\E[2J,";
const WIPING: &str = r"clear=\E[H\E[2J\E[3J,";
/// Bump when `WIPING` changes so stale caches are rebuilt.
const MARKER: &str = "v1";

/// Directory to export as `TERMINFO`, building it on first use.
pub fn dir() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    let cache = if cfg!(target_os = "macos") {
        home.join("Library/Caches/Silentium")
    } else {
        std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cache"))
            .join("silentium")
    };
    let dir = cache.join("terminfo");
    let marker = dir.join(MARKER);
    if marker.exists() {
        return Some(dir);
    }
    build(&dir).then(|| {
        let _ = std::fs::write(marker, "");
        dir
    })
}

fn build(dir: &PathBuf) -> bool {
    let Ok(out) = Command::new("infocmp")
        .args(["-x", "xterm-256color"])
        .output()
    else {
        return false;
    };
    let source = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() || !source.contains(STOCK) {
        return false;
    }
    let source = source.replace(STOCK, WIPING);
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let Ok(mut tic) = Command::new("tic")
        .args(["-x", "-o"])
        .arg(dir)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = tic.stdin.take() {
        let _ = stdin.write_all(source.as_bytes());
    }
    tic.wait().is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests;
