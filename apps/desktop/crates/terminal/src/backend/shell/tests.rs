use super::*;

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

#[test]
fn a_typed_directory_may_start_with_the_home_shortcut() {
    let home = Some(PathBuf::from("/home/me"));
    assert_eq!(expand_home("~", home.clone()), PathBuf::from("/home/me"));
    assert_eq!(
        expand_home("~/src", home.clone()),
        PathBuf::from("/home/me/src")
    );
    assert_eq!(expand_home("~x", home.clone()), PathBuf::from("~x"));
    assert_eq!(expand_home("/tmp", home), PathBuf::from("/tmp"));
}

#[test]
fn a_launch_names_its_program_without_the_directory() {
    let launch = Launch {
        program: Some("/opt/bin/fish".into()),
        ..Launch::default()
    };
    assert_eq!(launch.program_name(), "fish");
}
