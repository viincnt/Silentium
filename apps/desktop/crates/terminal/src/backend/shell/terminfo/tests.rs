use super::*;

/// `clear` must end with a history wipe, or the cleared screen survives as
/// scrollback. Runs the real shell through the app's own terminfo.
#[cfg(unix)]
#[test]
fn clear_leaves_no_scrollback() {
    let Some(dir) = dir() else {
        return; // no infocmp/tic here: nothing to check
    };
    let out = std::process::Command::new("tput")
        .arg("clear")
        .env("TERM", "xterm-256color")
        .env("TERMINFO", dir)
        .output()
        .unwrap();
    assert!(out.stdout.ends_with(b"\x1b[2J\x1b[3J"), "{:?}", out.stdout);
}
