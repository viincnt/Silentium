use std::time::Duration;

use super::*;

/// Spawns a real shell, so it is opt-in: `cargo test -- --ignored`.
#[test]
#[ignore]
fn no_login_banner() {
    let (session, _events) = Session::spawn(80, 24).unwrap();
    std::thread::sleep(Duration::from_secs(2));

    let term = session.term.lock();
    let screen: String = term
        .renderable_content()
        .display_iter
        .map(|cell| cell.c)
        .collect();
    eprintln!("{}", screen.trim());
    assert!(!screen.contains("Last login"), "banner is still printed");
}

#[test]
#[ignore]
fn shell_really_starts_in_the_launch_directory() {
    let (session, _events) = Session::spawn(80, 24).unwrap();
    std::thread::sleep(Duration::from_secs(1));
    session.write(b"pwd\r".as_slice());
    std::thread::sleep(Duration::from_secs(1));

    let term = session.term.lock();
    let screen: String = term
        .renderable_content()
        .display_iter
        .map(|c| c.c)
        .collect();
    let expected = start_dir(std::env::current_dir().ok(), std::env::home_dir()).unwrap();
    assert!(
        screen.contains(expected.to_str().unwrap()),
        "pwd did not print the start directory:\n{}",
        screen.trim()
    );
}

#[test]
fn starts_in_the_launch_directory_or_home() {
    let home = Some(PathBuf::from("/home/me"));
    let dir = std::env::temp_dir();
    // Opened from a terminal inside a directory: start there.
    assert_eq!(start_dir(Some(dir.clone()), home.clone()), Some(dir));
    // Opened from the Dock, Spotlight or Finder (cwd is `/`): start in home.
    assert_eq!(start_dir(Some(PathBuf::from("/")), home.clone()), home);
    // Unknown or missing directory: start in home.
    assert_eq!(start_dir(None, home.clone()), home);
    assert_eq!(
        start_dir(Some(PathBuf::from("/no/such/dir")), home.clone()),
        home
    );
}

/// `clear` must end with a history wipe, or the cleared screen survives as
/// scrollback. Runs the real shell through the app's own terminfo.
#[cfg(unix)]
#[test]
fn clear_leaves_no_scrollback() {
    let Some(dir) = crate::terminal::backend::terminfo::dir() else {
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

/// A program turning on mouse reporting and focus events must reach the grid.
#[test]
#[ignore]
fn mouse_and_focus_modes_reach_the_grid() {
    use alacritty_terminal::term::TermMode;

    let (session, _events) = Session::spawn(80, 24).unwrap();
    std::thread::sleep(Duration::from_secs(1));
    session.write(b"printf '\\033[?1002h\\033[?1006h\\033[?1004h'\r".as_slice());
    std::thread::sleep(Duration::from_secs(1));

    let mode = *session.term.lock().mode();
    assert!(mode.contains(TermMode::MOUSE_DRAG), "{mode:?}");
    assert!(mode.contains(TermMode::SGR_MOUSE), "{mode:?}");
    assert!(mode.contains(TermMode::FOCUS_IN_OUT), "{mode:?}");
}
