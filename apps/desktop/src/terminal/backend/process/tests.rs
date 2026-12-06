use super::*;

#[test]
fn a_name_loses_its_login_dash_and_blank_names_are_none() {
    assert_eq!(clean("-zsh\n"), Some("zsh".into()));
    assert_eq!(clean("vim"), Some("vim".into()));
    assert_eq!(clean(" \n"), None);
    assert_eq!(clean("-"), None);
}

#[test]
fn a_file_that_is_not_a_terminal_has_no_foreground() {
    let file = File::open("/dev/null").unwrap();
    assert_eq!(foreground_name(&file), None);
}
