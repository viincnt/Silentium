use std::ffi::OsString;

use super::*;

fn os(s: &str) -> Option<OsString> {
    Some(s.into())
}

#[test]
fn the_config_dir_prefers_its_own_variable_then_xdg_then_home() {
    let home = Some(PathBuf::from("/home/me"));
    assert_eq!(
        resolve(os("/own"), os("/xdg"), home.clone()),
        PathBuf::from("/own")
    );
    assert_eq!(
        resolve(None, os("/xdg"), home.clone()),
        PathBuf::from("/xdg/silentium")
    );
    assert_eq!(
        resolve(os(""), os(""), home),
        PathBuf::from("/home/me/.config/silentium")
    );
}

#[test]
fn a_file_is_replaced_whole() {
    let dir = std::env::temp_dir().join(format!("silentium-store-{}", std::process::id()));
    let file = dir.join("nested").join("a.toml");
    write_atomic(&file, "one").unwrap();
    write_atomic(&file, "two").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "two");
    assert!(!file.with_extension("tmp").exists());
    let _ = fs::remove_dir_all(dir);
}
