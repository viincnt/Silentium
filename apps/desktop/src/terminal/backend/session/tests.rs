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
fn shell_really_starts_in_home() {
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
    let home = std::env::home_dir().unwrap();
    assert!(
        screen.contains(home.to_str().unwrap()),
        "pwd did not print home:\n{}",
        screen.trim()
    );
}

#[test]
fn starts_in_the_home_directory() {
    let options = shell_options();
    assert_eq!(options.working_directory, std::env::home_dir());
    assert!(options.working_directory.is_some());
}
