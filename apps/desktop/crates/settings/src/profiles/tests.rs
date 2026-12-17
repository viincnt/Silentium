use super::*;

fn names(profiles: &Profiles) -> Vec<&str> {
    profiles.list.iter().map(|p| p.name.as_str()).collect()
}

#[test]
fn a_hand_edited_list_is_made_usable() {
    let mut profiles = Profiles {
        default: "gone".into(),
        list: vec![Profile::new("a"), Profile::new("a"), Profile::new("  ")],
        ..Profiles::default()
    };
    profiles.clamp();
    assert_eq!(names(&profiles), ["a", "a 2", "Profile"]);
    assert_eq!(profiles.default, "a");

    let mut empty = Profiles {
        default: String::new(),
        list: Vec::new(),
        ..Profiles::default()
    };
    empty.clamp();
    assert_eq!(empty, Profiles::default());
}

#[test]
fn added_and_copied_profiles_get_free_names() {
    let mut profiles = Profiles::default();
    assert_eq!(profiles.add("Default"), 1);
    assert_eq!(profiles.duplicate(0), 1);
    assert_eq!(names(&profiles), ["Default", "Default copy", "Default 2"]);
}

#[test]
fn the_last_profile_stays_and_the_default_moves_when_it_goes() {
    let mut profiles = Profiles::default();
    assert!(!profiles.remove(0));
    profiles.add("Work");
    profiles.set_default(1);
    assert!(profiles.remove(1));
    assert_eq!(profiles.default, "Default");
    assert!(!profiles.remove(5));
}

#[test]
fn renaming_follows_the_default_and_refuses_a_taken_name() {
    let mut profiles = Profiles::default();
    profiles.add("Work");
    assert!(!profiles.rename(1, "Default"));
    assert!(!profiles.rename(1, " "));
    assert!(profiles.rename(1, "Work"));
    assert!(profiles.rename(0, "Home"));
    assert_eq!(profiles.default, "Home");
    assert_eq!(profiles.default_index(), 0);
}

#[test]
fn arguments_are_typed_as_a_line() {
    assert_eq!(Profile::parse_args("  -l   -i "), ["-l", "-i"]);
    assert!(Profile::parse_args("").is_empty());
    assert_eq!(Profile::default().args_line(), "-l");
}

#[test]
fn the_builtin_profile_cannot_be_deleted_and_copies_are_not_builtin() {
    let mut profiles = Profiles::default();
    profiles.add("Work");
    assert!(!profiles.remove(0));
    let copy = profiles.duplicate(0);
    assert!(!profiles.list[copy].builtin);
    assert!(profiles.remove(copy));
}

#[test]
fn a_list_with_no_builtin_profile_gets_one() {
    let mut profiles = Profiles {
        default: "a".into(),
        list: vec![Profile::new("a"), Profile::new("b")],
        ..Profiles::default()
    };
    profiles.clamp();
    assert!(profiles.list[0].builtin);
    assert!(!profiles.list[1].builtin);
}

#[test]
fn a_profile_written_by_hand_is_the_users_own() {
    let profiles: Profiles = toml::from_str(
        r#"
        [[list]]
        name = "Default"
        builtin = true

        [[list]]
        name = "Ubuntu"
        icon = "ubuntu"
        "#,
    )
    .unwrap();
    assert!(profiles.list[0].builtin);
    assert!(!profiles.list[1].builtin);
}

#[test]
fn a_new_install_has_only_the_shell_of_the_user() {
    let profiles = Profiles::default();
    assert_eq!(profiles.list.len(), 1);
    let only = &profiles.list[0];
    assert!(only.builtin);
    assert!(only.shell.is_empty(), "empty means $SHELL");
    assert_eq!(profiles.default, only.name);
}

#[test]
fn importing_adds_what_is_new_and_takes_the_default() {
    let mut profiles = Profiles::default();
    let imported = crate::wt::Imported {
        profiles: vec![Profile::new("Default"), Profile::new("Ubuntu")],
        default: Some("Ubuntu".into()),
    };
    assert_eq!(profiles.import(imported), 1);
    assert_eq!(names(&profiles), ["Default", "Ubuntu"]);
    assert_eq!(profiles.default, "Ubuntu");
    assert!(profiles.imported);
}
