//! Which key sequence runs which command: the defaults, with what the user
//! changed in place of them. A sequence is a list of tokens: a character
//! (`g`, `$`), or a name in angle brackets (`<c-d>` is Ctrl+D, `<esc>`).

use gpui::Keystroke;

use super::{
    commands::{Cmd, NORMAL_COMMANDS},
    keys::Press,
};

/// What the keys typed so far come to.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Lookup {
    /// They run this.
    Run(Cmd),
    /// They are the start of a longer sequence.
    Pending,
    /// They are nothing.
    Nothing,
}

#[derive(Clone, Default)]
pub struct Keymap {
    entries: Vec<(Vec<String>, Cmd)>,
}

impl Keymap {
    /// The map in use: for each command, `changed(id)` if the user changed
    /// it, else its defaults.
    pub fn new(changed: impl Fn(&str) -> Option<Vec<String>>) -> Self {
        let mut entries = Vec::new();
        for command in &NORMAL_COMMANDS {
            let sequences = changed(command.id)
                .unwrap_or_else(|| command.defaults.iter().map(|s| (*s).to_owned()).collect());
            for sequence in sequences {
                let tokens = parse_sequence(&sequence);
                if !tokens.is_empty() {
                    entries.push((tokens, command.cmd));
                }
            }
        }
        Self { entries }
    }

    /// What `typed` comes to; `selecting` is whether text is being selected,
    /// which is when the keys of copying the selection count.
    pub(super) fn lookup(&self, typed: &[String], selecting: bool) -> Lookup {
        let mut exact = None;
        let mut longer = false;
        for (tokens, cmd) in &self.entries {
            if cmd.visual_only() && !selecting {
                continue;
            }
            if cmd.visual_only() && tokens == typed {
                return Lookup::Run(*cmd);
            }
            if tokens == typed {
                exact = Some(*cmd);
            } else if tokens.starts_with(typed) {
                longer = true;
            }
        }
        match (exact, longer) {
            (Some(cmd), false) => Lookup::Run(cmd),
            (_, true) => Lookup::Pending,
            (None, false) => Lookup::Nothing,
        }
    }

    /// The sequences that run `cmd`, as text.
    pub fn sequences_of(&self, cmd: Cmd) -> Vec<String> {
        self.entries
            .iter()
            .filter(|(_, c)| *c == cmd)
            .map(|(tokens, _)| tokens.concat())
            .collect()
    }
}

/// The tokens of a sequence: `"gg"` is `g`, `g`; `"<c-d>x"` is `<c-d>`, `x`.
pub fn parse_sequence(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '<'
            && let Some(len) = chars[i + 1..].iter().position(|c| *c == '>')
            && len > 0
            && len <= 12
            && !chars[i + 1..i + 1 + len].contains(&'<')
        {
            tokens.push(chars[i..i + len + 2].iter().collect());
            i += len + 2;
        } else {
            tokens.push(chars[i].to_string());
            i += 1;
        }
    }
    tokens
}

/// The names a key can have in a sequence, besides the character it types.
const NAMED: [&str; 11] = [
    "enter",
    "tab",
    "backspace",
    "delete",
    "left",
    "right",
    "up",
    "down",
    "home",
    "end",
    "pageup",
];

/// The token for a key press, when a sequence can have it.
pub(super) fn token(press: &Press) -> Option<String> {
    match press {
        Press::Char(' ') => Some("<space>".into()),
        Press::Char(c) => Some(c.to_string()),
        Press::Ctrl(c) => Some(format!("<c-{c}>")),
        Press::Named(name) => match name.as_str() {
            "escape" => Some("<esc>".into()),
            "pagedown" => Some("<pagedown>".into()),
            name if NAMED.contains(&name) => Some(format!("<{name}>")),
            name if name
                .strip_prefix('f')
                .is_some_and(|n| n.parse::<u8>().is_ok()) =>
            {
                Some(format!("<{name}>"))
            }
            _ => None,
        },
    }
}

/// The token a key press makes, for recording a new sequence in the settings.
pub fn normal_token(key: &Keystroke) -> Option<String> {
    let mods = &key.modifiers;
    if mods.platform || mods.alt {
        return None;
    }
    token(&super::keys::press(key))
}

/// The caps to draw for a sequence: `["⌃", "D"]` for `<c-d>`, a cap for each
/// character of `gg`.
pub fn sequence_caps(sequence: &str) -> Vec<String> {
    parse_sequence(sequence)
        .into_iter()
        .flat_map(
            |token| match token.strip_prefix('<').and_then(|t| t.strip_suffix('>')) {
                Some(name) if name.starts_with("c-") => {
                    vec!["\u{2303}".to_owned(), name[2..].to_uppercase()]
                }
                Some("esc") => vec!["\u{238b}".into()],
                Some("enter") => vec!["\u{21a9}".into()],
                Some("tab") => vec!["\u{21e5}".into()],
                Some("backspace") => vec!["\u{232b}".into()],
                Some("delete") => vec!["\u{2326}".into()],
                Some("space") => vec!["Space".into()],
                Some("left") => vec!["\u{2190}".into()],
                Some("right") => vec!["\u{2192}".into()],
                Some("up") => vec!["\u{2191}".into()],
                Some("down") => vec!["\u{2193}".into()],
                Some("home") => vec!["Home".into()],
                Some("end") => vec!["End".into()],
                Some("pageup") => vec!["PgUp".into()],
                Some("pagedown") => vec!["PgDn".into()],
                Some(name) => vec![name.to_uppercase()],
                None => vec![token],
            },
        )
        .collect()
}

/// Whether two sequences cannot both be in use: they are the same, or one
/// starts the other (typing the short one would never get to the long one).
pub fn sequences_clash(a: &str, b: &str) -> bool {
    let (a, b) = (parse_sequence(a), parse_sequence(b));
    a.starts_with(&b) || b.starts_with(&a)
}
