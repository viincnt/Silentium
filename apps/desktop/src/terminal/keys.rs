//! Translates key presses into the bytes a terminal program expects.

use gpui::Keystroke;

pub fn key_bytes(k: &Keystroke, app_cursor: bool) -> Option<Vec<u8>> {
    let m = &k.modifiers;
    if m.platform {
        return None;
    }
    let esc = |s: &str| Some(s.as_bytes().to_vec());
    let arrow = |c: char| {
        let pre = if app_cursor { "\x1bO" } else { "\x1b[" };
        Some(format!("{pre}{c}").into_bytes())
    };
    match k.key.as_str() {
        "enter" => return esc("\r"),
        "tab" => return esc(if m.shift { "\x1b[Z" } else { "\t" }),
        "escape" => return esc("\x1b"),
        "backspace" => return esc("\x7f"),
        "up" => return arrow('A'),
        "down" => return arrow('B'),
        "right" => return arrow('C'),
        "left" => return arrow('D'),
        "home" => return esc("\x1b[H"),
        "end" => return esc("\x1b[F"),
        "delete" => return esc("\x1b[3~"),
        "pageup" => return esc("\x1b[5~"),
        "pagedown" => return esc("\x1b[6~"),
        _ => {}
    }
    if m.control {
        if k.key == "space" {
            return Some(vec![0]);
        }
        let mut chars = k.key.chars();
        if let (Some(c), None) = (chars.next(), chars.next())
            && c.is_ascii_alphabetic()
        {
            return Some(vec![c.to_ascii_lowercase() as u8 - b'a' + 1]);
        }
    }
    let text = k.key_char.as_deref()?;
    let mut out = Vec::new();
    if m.alt {
        out.push(0x1b);
    }
    out.extend_from_slice(text.as_bytes());
    Some(out)
}

pub fn arrow_bytes(up: bool) -> &'static [u8] {
    if up { b"\x1b[A" } else { b"\x1b[B" }
}

#[cfg(test)]
mod tests {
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
    fn printable_text_passes_through() {
        assert_eq!(
            key_bytes(&plain("a", Some("a")), false),
            Some(b"a".to_vec())
        );
        assert_eq!(
            key_bytes(&plain("c", Some("ç")), false),
            Some("ç".as_bytes().to_vec())
        );
    }

    #[test]
    fn named_keys() {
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
    }

    #[test]
    fn arrows_follow_cursor_mode() {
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
    }

    #[test]
    fn control_letters_become_control_codes() {
        let ctrl = with(|m| m.control = true);
        assert_eq!(key_bytes(&key("c", Some("c"), ctrl), false), Some(vec![3]));
        assert_eq!(key_bytes(&key("d", Some("d"), ctrl), false), Some(vec![4]));
        assert_eq!(
            key_bytes(&key("space", Some(" "), ctrl), false),
            Some(vec![0])
        );
    }

    #[test]
    fn alt_prefixes_escape() {
        let alt = with(|m| m.alt = true);
        assert_eq!(
            key_bytes(&key("b", Some("b"), alt), false),
            Some(b"\x1bb".to_vec())
        );
    }

    #[test]
    fn command_key_is_not_sent_to_the_shell() {
        let cmd = with(|m| m.platform = true);
        assert_eq!(key_bytes(&key("c", Some("c"), cmd), false), None);
    }

    #[test]
    fn keys_without_text_are_ignored() {
        assert_eq!(key_bytes(&plain("f13", None), false), None);
    }

    #[test]
    fn wheel_arrows() {
        assert_eq!(arrow_bytes(true), b"\x1b[A");
        assert_eq!(arrow_bytes(false), b"\x1b[B");
    }
}
