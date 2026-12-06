use gpui::Modifiers;

use super::*;

fn key(name: &str, text: Option<&str>, modifiers: Modifiers) -> Keystroke {
    Keystroke {
        modifiers,
        key: name.into(),
        key_char: text.map(Into::into),
    }
}

/// Modifiers by letter: `c`ontrol, `a`lt, `s`hift, `p`latform (Cmd).
fn mods(spec: &str) -> Modifiers {
    Modifiers {
        control: spec.contains('c'),
        alt: spec.contains('a'),
        shift: spec.contains('s'),
        platform: spec.contains('p'),
        ..Modifiers::default()
    }
}

/// What `(modifiers, key, character)` sends, out of application cursor mode.
fn sends(spec: &str, name: &str, text: Option<&str>) -> Option<Vec<u8>> {
    key_bytes(&key(name, text, mods(spec)), false)
}

#[test]
fn keys_that_send_nothing() {
    for (spec, name, text) in [
        ("", "a", Some("a")),
        ("", "c", Some("ç")),
        // A dead key reports its accent as the character; it must not be sent.
        ("", "'", Some("´")),
        ("", "space", Some(" ")),
        ("p", "c", Some("c")),
        ("", "f13", None),
    ] {
        assert_eq!(sends(spec, name, text), None, "{spec}+{name}");
    }
}

#[test]
fn named_keys_arrows_and_the_wheel() {
    for (spec, name, bytes) in [
        ("", "enter", &b"\r"[..]),
        ("", "escape", b"\x1b"),
        ("", "backspace", b"\x7f"),
        ("", "delete", b"\x1b[3~"),
        ("", "tab", b"\t"),
        ("s", "tab", b"\x1b[Z"),
        ("", "up", b"\x1b[A"),
    ] {
        assert_eq!(
            sends(spec, name, None).as_deref(),
            Some(bytes),
            "{spec}+{name}"
        );
    }
    // Application cursor mode.
    let app = |name| key_bytes(&key(name, None, mods("")), true);
    assert_eq!(app("up").as_deref(), Some(&b"\x1bOA"[..]));
    assert_eq!(app("left").as_deref(), Some(&b"\x1bOD"[..]));

    assert_eq!(arrow_bytes(true), b"\x1b[A");
    assert_eq!(arrow_bytes(false), b"\x1b[B");
}

#[test]
fn control_alt_and_option_combinations() {
    for (spec, name, text, bytes) in [
        ("c", "c", Some("c"), &[3u8][..]),
        ("c", "d", Some("d"), &[4]),
        ("c", "space", Some(" "), &[0]),
        ("a", "b", Some("b"), b"\x1bb"),
        // Option+b is "∫" on macOS; the shell must see ESC b to move back a word.
        ("a", "b", Some("∫"), b"\x1bb"),
        ("as", "b", Some("Í"), b"\x1bB"),
        ("a", "left", None, b"\x1bb"),
        ("a", "right", None, b"\x1bf"),
        ("a", "backspace", None, b"\x1b\x7f"),
    ] {
        assert_eq!(
            sends(spec, name, text).as_deref(),
            Some(bytes),
            "{spec}+{name}"
        );
    }
}
