//! Reading a key press for normal mode, and what each key stands for.

use alacritty_terminal::vi_mode::ViMotion;
use gpui::Keystroke;

/// A key press, as normal mode takes it.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Press {
    /// A character typed, with its case: `G` is not `g`.
    Char(char),
    /// A letter with Ctrl held.
    Ctrl(char),
    /// A key with a name instead of a character: `escape`, `enter`...
    Named(String),
}

pub(super) fn press(key: &Keystroke) -> Press {
    let mods = &key.modifiers;
    let mut letters = key.key.chars();
    if let (true, Some(letter), None) = (
        mods.control && !mods.alt && !mods.platform,
        letters.next(),
        letters.next(),
    ) {
        return Press::Ctrl(letter);
    }
    let typed = key.key_char.as_deref().and_then(|text| {
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if !c.is_control() => Some(c),
            _ => None,
        }
    });
    match typed {
        Some(c) => Press::Char(c),
        None => Press::Named(key.key.clone()),
    }
}

/// The motion a key makes, in vi's terms.
pub(super) fn motion_of(c: char) -> Option<ViMotion> {
    Some(match c {
        'h' => ViMotion::Left,
        'j' => ViMotion::Down,
        'k' => ViMotion::Up,
        'l' => ViMotion::Right,
        'w' => ViMotion::SemanticRight,
        'b' => ViMotion::SemanticLeft,
        'e' => ViMotion::SemanticRightEnd,
        'W' => ViMotion::WordRight,
        'B' => ViMotion::WordLeft,
        'E' => ViMotion::WordRightEnd,
        '0' => ViMotion::First,
        '^' => ViMotion::FirstOccupied,
        '$' => ViMotion::Last,
        'H' => ViMotion::High,
        'M' => ViMotion::Middle,
        'L' => ViMotion::Low,
        '{' => ViMotion::ParagraphUp,
        '}' => ViMotion::ParagraphDown,
        '%' => ViMotion::Bracket,
        _ => return None,
    })
}

/// The keys the hints are named with: the home row, easy to reach.
const ALPHABET: &str = "asdfghjkl";

/// `n` names of the same length, none the start of another.
pub(super) fn labels(n: usize) -> Vec<String> {
    let letters: Vec<char> = ALPHABET.chars().collect();
    let base = letters.len();
    let mut length = 1;
    while base.pow(length as u32) < n {
        length += 1;
    }
    (0..n)
        .map(|mut i| {
            let mut name = vec![letters[0]; length];
            for slot in name.iter_mut().rev() {
                *slot = letters[i % base];
                i /= base;
            }
            name.into_iter().collect()
        })
        .collect()
}

/// A pattern that matches `text` as it is, and ignores the case of it when it
/// has no capital letter (smart case, as in Vimium and vim).
pub(super) fn literal_pattern(text: &str) -> String {
    let mut pattern = String::new();
    if !text.chars().any(char::is_uppercase) {
        pattern.push_str("(?i)");
    }
    for c in text.chars() {
        if "\\.+*?()|[]{}^$#&-~".contains(c) {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern
}
