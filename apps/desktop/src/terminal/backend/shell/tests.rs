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
