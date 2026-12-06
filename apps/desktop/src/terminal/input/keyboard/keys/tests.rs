use gpui::Modifiers;

use super::*;

fn key(name: &str, text: Option<&str>, modifiers: Modifiers) -> Keystroke {
    Keystroke {
        modifiers,
        key: name.into(),
        key_char: text.map(Into::into),
    }
}

fn plain(name: &str, text: Option<&str>) -> Keystroke {
    key(name, text, Modifiers::default())
}

fn with(f: impl FnOnce(&mut Modifiers)) -> Modifiers {
    let mut m = Modifiers::default();
    f(&mut m);
    m
}

#[test]
fn keys_that_send_nothing() {
    assert_eq!(key_bytes(&plain("a", Some("a")), false), None);
    assert_eq!(key_bytes(&plain("c", Some("ç")), false), None);
    // A dead key reports its accent as the character; it must not be sent.
    assert_eq!(key_bytes(&plain("'", Some("´")), false), None);
    assert_eq!(key_bytes(&plain("space", Some(" ")), false), None);

    let cmd = with(|m| m.platform = true);
    assert_eq!(key_bytes(&key("c", Some("c"), cmd), false), None);

    assert_eq!(key_bytes(&plain("f13", None), false), None);
}

#[test]
fn named_keys_arrows_and_the_wheel() {
    assert_eq!(
        key_bytes(&plain("enter", None), false),
        Some(b"\r".to_vec())
    );
    assert_eq!(
        key_bytes(&plain("escape", None), false),
        Some(b"\x1b".to_vec())
    );
    assert_eq!(
        key_bytes(&plain("backspace", None), false),
        Some(b"\x7f".to_vec())
    );
    assert_eq!(
        key_bytes(&plain("delete", None), false),
        Some(b"\x1b[3~".to_vec())
    );
    assert_eq!(key_bytes(&plain("tab", None), false), Some(b"\t".to_vec()));
    let shift_tab = key("tab", None, with(|m| m.shift = true));
    assert_eq!(key_bytes(&shift_tab, false), Some(b"\x1b[Z".to_vec()));

    assert_eq!(
        key_bytes(&plain("up", None), false),
        Some(b"\x1b[A".to_vec())
    );
    assert_eq!(
        key_bytes(&plain("up", None), true),
        Some(b"\x1bOA".to_vec())
    );
    assert_eq!(
        key_bytes(&plain("left", None), true),
        Some(b"\x1bOD".to_vec())
    );

    assert_eq!(arrow_bytes(true), b"\x1b[A");
    assert_eq!(arrow_bytes(false), b"\x1b[B");
}

#[test]
fn control_alt_and_option_combinations() {
    let ctrl = with(|m| m.control = true);
    assert_eq!(key_bytes(&key("c", Some("c"), ctrl), false), Some(vec![3]));
    assert_eq!(key_bytes(&key("d", Some("d"), ctrl), false), Some(vec![4]));
    assert_eq!(
        key_bytes(&key("space", Some(" "), ctrl), false),
        Some(vec![0])
    );

    let alt = with(|m| m.alt = true);
    assert_eq!(
        key_bytes(&key("b", Some("b"), alt), false),
        Some(b"\x1bb".to_vec())
    );

    let alt = with(|m| m.alt = true);
    // Option+b is "∫" on macOS; the shell must see ESC b to move back a word.
    assert_eq!(
        key_bytes(&key("b", Some("∫"), alt), false),
        Some(b"\x1bb".to_vec())
    );
    let alt_shift = with(|m| {
        m.alt = true;
        m.shift = true;
    });
    assert_eq!(
        key_bytes(&key("b", Some("Í"), alt_shift), false),
        Some(b"\x1bB".to_vec())
    );

    let alt = with(|m| m.alt = true);
    assert_eq!(
        key_bytes(&key("left", None, alt), false),
        Some(b"\x1bb".to_vec())
    );
    assert_eq!(
        key_bytes(&key("right", None, alt), false),
        Some(b"\x1bf".to_vec())
    );
    assert_eq!(
        key_bytes(&key("backspace", None, alt), false),
        Some(b"\x1b\x7f".to_vec())
    );
}
