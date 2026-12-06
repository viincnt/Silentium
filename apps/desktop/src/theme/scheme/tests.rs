use super::*;

#[test]
fn colors_are_read_in_every_spelling_and_nothing_else() {
    assert_eq!(Hex::parse("#1e2024"), Some(Hex(0x1e2024)));
    assert_eq!(Hex::parse(" 1E2024 "), Some(Hex(0x1e2024)));
    assert_eq!(Hex::parse("#fa0"), Some(Hex(0xffaa00)));
    for bad in ["", "#", "#12345", "#1234567", "#gggggg", "red"] {
        assert_eq!(Hex::parse(bad), None, "{bad}");
    }
}

#[test]
fn a_scheme_survives_a_round_trip_through_toml() {
    let scheme = crate::theme::builtin::dark();
    let text = scheme.to_toml();
    assert!(text.contains("background = \"#"));
    assert_eq!(Scheme::from_toml(&text).unwrap(), scheme);
}

#[test]
fn a_scheme_with_a_broken_color_is_refused() {
    let text = crate::theme::builtin::dark()
        .to_toml()
        .replace("#1e2024", "nope");
    assert!(Scheme::from_toml(&text).is_err());
}

#[test]
fn mixing_goes_from_one_color_to_the_other() {
    assert_eq!(mix(0x000000, 0xffffff, 0.0), 0x000000);
    assert_eq!(mix(0x000000, 0xffffff, 1.0), 0xffffff);
    assert_eq!(mix(0x000000, 0xff8000, 0.5), 0x804000);
}

#[test]
fn a_slot_reads_and_writes_its_own_color() {
    let mut scheme = crate::theme::builtin::dark();
    assert_eq!(Slot::all().count(), 20);
    for (i, slot) in Slot::all().enumerate() {
        scheme.set_color(slot, Hex(i as u32));
    }
    assert_eq!(scheme.background, Hex(0));
    assert_eq!(scheme.selection, Hex(3));
    assert_eq!(scheme.ansi[15], Hex(19));
    assert_eq!(scheme.color(Slot::Ansi(2)), Hex(6));
}
