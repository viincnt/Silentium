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
    let expected =
        super::shell::start_dir(std::env::current_dir().ok(), std::env::home_dir()).unwrap();
    assert!(
        screen.contains(expected.to_str().unwrap()),
        "pwd did not print the start directory:\n{}",
        screen.trim()
    );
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

#[test]
#[ignore]
fn foreground_is_the_shell_then_the_command_running_in_it() {
    let (session, _events) = Session::spawn(80, 24).unwrap();
    std::thread::sleep(Duration::from_secs(2));
    let shell = shell::program();
    let shell = shell.rsplit('/').next().unwrap().to_owned();
    assert_eq!(session.foreground(), Some(shell));

    session.write(&b"sleep 5\n"[..]);
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(session.foreground(), Some("sleep".into()));
}
