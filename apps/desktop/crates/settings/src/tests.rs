use super::*;

fn temp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("silentium-settings-{}-{name}", std::process::id()))
}

#[test]
fn settings_survive_a_round_trip_and_a_missing_key_means_the_default() {
    let path = temp("round").join("settings.toml");
    let mut settings = Settings::default();
    settings.appearance.font.size = 18.0;
    settings.appearance.window.opacity = 0.8;
    settings.save_to(&path);
    assert_eq!(Settings::load_from(&path), settings);

    // A file that only says one thing keeps the defaults for the rest.
    fs::write(&path, "[appearance.font]\nsize = 20\n").unwrap();
    let loaded = Settings::load_from(&path);
    assert_eq!(loaded.appearance.font.size, 20.0);
    assert_eq!(loaded.appearance.font.family, "OpenMono Nerd");
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_missing_file_is_the_defaults_and_a_broken_one_is_set_aside() {
    let dir = temp("broken");
    let path = dir.join("settings.toml");
    assert_eq!(Settings::load_from(&path), Settings::default());

    fs::create_dir_all(&dir).unwrap();
    fs::write(&path, "this is [not toml").unwrap();
    assert_eq!(Settings::load_from(&path), Settings::default());
    assert!(!path.exists());
    assert!(path.with_extension("toml.broken").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn profiles_survive_a_round_trip_and_a_broken_list_is_mended_on_load() {
    let path = temp("profiles").join("settings.toml");
    let mut settings = Settings::default();
    let ix = settings.profiles.add("Work");
    settings.profiles.list[ix].dir = "~/work".into();
    settings.profiles.set_default(ix);
    settings.save_to(&path);
    assert_eq!(Settings::load_from(&path), settings);

    fs::write(&path, "[profiles]\ndefault = \"nope\"\nlist = []\n").unwrap();
    assert_eq!(Settings::load_from(&path).profiles, Profiles::default());
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn the_dismissed_update_is_kept_and_starts_empty() {
    let path = temp("dismissed").join("settings.toml");
    assert_eq!(Settings::load_from(&path).updates.dismissed, "");
    let mut settings = Settings::default();
    settings.updates.dismissed = "1.1.0".into();
    settings.save_to(&path);
    assert_eq!(Settings::load_from(&path).updates.dismissed, "1.1.0");
    let _ = fs::remove_dir_all(path.parent().unwrap());
}
