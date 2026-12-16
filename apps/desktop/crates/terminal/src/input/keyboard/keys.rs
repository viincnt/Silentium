//! Translates key presses into the bytes a terminal program expects.

use gpui::Keystroke;

/// Whether Option acts as Meta (an ESC prefix: `Option+b` moves back a word)
/// instead of composing characters (`Option+b` = "∫"). Dead keys still compose.
/// Becomes a setting once there is a config file.
const OPTION_AS_META: bool = true;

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
    // Option as Meta: word movement and word deletion in the shell.
    if m.alt && OPTION_AS_META && !m.control {
        match k.key.as_str() {
            "left" => return esc("\x1bb"),
            "right" => return esc("\x1bf"),
            "backspace" => return esc("\x1b\x7f"),
            "delete" => return esc("\x1bd"),
            _ => {}
        }
    }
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
    // Plain text is not sent from here: the input method delivers it, which is
    // what makes dead keys and accents work (see `EntityInputHandler`). The one
    // exception is Alt as Meta: an ESC prefix. On macOS, Option changes the
    // character it types (Option+a is "å"), so with `OPTION_AS_META` the base
    // key is sent instead; without it, that text goes through the input method.
    if !m.alt || m.control {
        return None;
    }
    let text = k.key_char.as_deref()?;
    let mut chars = k.key.chars();
    let base = match (chars.next(), chars.next()) {
        (Some(c), None) if OPTION_AS_META => {
            if m.shift {
                c.to_uppercase().to_string()
            } else {
                c.to_string()
            }
        }
        _ if text == k.key => text.to_owned(),
        _ => return None,
    };
    let mut out = vec![0x1b];
    out.extend_from_slice(base.as_bytes());
    Some(out)
}

pub fn arrow_bytes(up: bool) -> &'static [u8] {
    if up { b"\x1b[A" } else { b"\x1b[B" }
}

#[cfg(test)]
mod tests;
