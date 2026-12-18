//! The keyboard shortcuts of the app: what there is, the key each starts
//! with, and putting the keys in use (the defaults, or what the user chose
//! in the settings) in place.
//!
//! Each shortcut has an id, kept in `settings.toml` when its key is changed,
//! and the action it runs. A changed key replaces all of the defaults.

use gpui::{App, KeyBinding, Keystroke};
use i18n::Msg;
use settings::Keybindings;

use crate::{
    app::{
        CloseTab, Hide, HideOthers, NewTab, NextTab, OpenAbout, OpenDocs, OpenSettings, PrevTab,
        Quit, ToggleDebugHud, ToggleNormalMode,
    },
    menubar,
};

/// Where the settings list a shortcut.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Tabs,
    Terminal,
    App,
    System,
}

impl Group {
    pub const ALL: [Self; 4] = [Self::Tabs, Self::Terminal, Self::App, Self::System];

    pub fn title(self) -> Msg {
        match self {
            Self::Tabs => Msg::GroupTabs,
            Self::Terminal => Msg::GroupTerminal,
            Self::App => Msg::GroupApp,
            Self::System => Msg::GroupSystem,
        }
    }
}

pub struct Shortcut {
    pub id: &'static str,
    pub group: Group,
    pub label: Msg,
    /// Keystrokes on macOS, in GPUI's spelling (`cmd-shift-]`).
    mac: &'static [&'static str],
    /// Keystrokes elsewhere, where Cmd is the Windows key and no shortcut
    /// should need it.
    other: &'static [&'static str],
    /// Whether it means anything outside macOS (there is no hiding an app).
    pub everywhere: bool,
    bind: fn(&str) -> KeyBinding,
}

macro_rules! shortcut {
    // The same keys everywhere.
    ($id:literal, $group:expr, $label:expr, [$($key:literal),*], $action:expr) => {
        shortcut!($id, $group, $label, [$($key),*], [$($key),*], $action)
    };
    // Other keys outside macOS.
    ($id:literal, $group:expr, $label:expr, [$($key:literal),*], [$($other:literal),*], $action:expr) => {
        Shortcut {
            id: $id,
            group: $group,
            label: $label,
            mac: &[$($key),*],
            other: &[$($other),*],
            everywhere: true,
            bind: |keys| KeyBinding::new(keys, $action, None),
        }
    };
    // macOS only.
    ($id:literal, $group:expr, $label:expr, [$($key:literal),*], mac_only, $action:expr) => {
        Shortcut {
            id: $id,
            group: $group,
            label: $label,
            mac: &[$($key),*],
            other: &[],
            everywhere: false,
            bind: |keys| KeyBinding::new(keys, $action, None),
        }
    };
}

pub static ALL: [Shortcut; 12] = [
    shortcut!(
        "new_tab",
        Group::Tabs,
        Msg::KeyNewTab,
        ["cmd-t"],
        ["ctrl-shift-t"],
        NewTab
    ),
    shortcut!(
        "close_tab",
        Group::Tabs,
        Msg::KeyCloseTab,
        ["cmd-w"],
        ["ctrl-shift-w"],
        CloseTab
    ),
    shortcut!(
        "next_tab",
        Group::Tabs,
        Msg::KeyNextTab,
        ["ctrl-tab", "cmd-shift-]"],
        ["ctrl-tab"],
        NextTab
    ),
    shortcut!(
        "prev_tab",
        Group::Tabs,
        Msg::KeyPrevTab,
        ["ctrl-shift-tab", "cmd-shift-["],
        ["ctrl-shift-tab"],
        PrevTab
    ),
    shortcut!(
        "normal_mode",
        Group::Terminal,
        Msg::KeyNormalMode,
        ["ctrl-shift-space"],
        ToggleNormalMode
    ),
    shortcut!(
        "debug_hud",
        Group::Terminal,
        Msg::KeyDebugHud,
        ["ctrl-alt-f"],
        ToggleDebugHud
    ),
    shortcut!(
        "settings",
        Group::App,
        Msg::KeyOpenSettings,
        ["cmd-,"],
        ["ctrl-,"],
        OpenSettings
    ),
    shortcut!("about", Group::App, Msg::KeyOpenAbout, [], OpenAbout),
    shortcut!("docs", Group::App, Msg::KeyOpenDocs, [], OpenDocs),
    shortcut!(
        "hide",
        Group::System,
        Msg::KeyHide,
        ["cmd-h"],
        mac_only,
        Hide
    ),
    shortcut!(
        "hide_others",
        Group::System,
        Msg::KeyHideOthers,
        ["cmd-alt-h"],
        mac_only,
        HideOthers
    ),
    shortcut!(
        "quit",
        Group::System,
        Msg::KeyQuit,
        ["cmd-q"],
        ["ctrl-shift-q"],
        Quit
    ),
];

impl Shortcut {
    /// The keystrokes in use: the one the user chose, else the defaults.
    pub fn keys(&self, changed: &Keybindings) -> Vec<String> {
        match changed.get(self.id) {
            Some(key) => vec![key.to_owned()],
            None => self.defaults().iter().map(|k| (*k).to_owned()).collect(),
        }
    }

    /// The keystrokes it starts with on this system.
    pub fn defaults(&self) -> &'static [&'static str] {
        if cfg!(target_os = "macos") {
            self.mac
        } else {
            self.other
        }
    }

    /// Whether this system has it: the settings list only these.
    pub fn listed(&self) -> bool {
        self.everywhere || cfg!(target_os = "macos")
    }

    pub fn is_changed(&self, changed: &Keybindings) -> bool {
        changed.get(self.id).is_some()
    }
}

/// Puts the keys in place, and the menus that show them.
pub fn apply(changed: &Keybindings, cx: &mut App) {
    cx.clear_key_bindings();
    let bindings: Vec<KeyBinding> = ALL
        .iter()
        .flat_map(|shortcut| {
            shortcut
                .keys(changed)
                .into_iter()
                .filter(|keys| Keystroke::parse(keys).is_ok())
                .map(|keys| (shortcut.bind)(&keys))
                .collect::<Vec<_>>()
        })
        .collect();
    cx.bind_keys(bindings);
    menubar::set_menus(cx);
}

/// Takes every key away, so a press reaches the screen instead of running its
/// action: while the settings wait for the keys of a new shortcut.
pub fn suspend(cx: &mut App) {
    cx.clear_key_bindings();
    menubar::set_menus(cx);
}

/// The keystroke a key press makes, in the spelling the settings keep, or
/// `None` when it is not one a shortcut can have: it needs ⌘, ⌃ or ⌥ (or be
/// a function key), so typing never runs one.
pub fn record(keystroke: &Keystroke) -> Option<String> {
    let m = &keystroke.modifiers;
    let function = keystroke
        .key
        .strip_prefix('f')
        .is_some_and(|n| n.parse::<u8>().is_ok());
    (m.platform || m.control || m.alt || function).then(|| keystroke.unparse())
}

/// The shortcut that already has `keystroke`, other than `except`.
pub fn taken_by(keystroke: &str, except: &str, changed: &Keybindings) -> Option<&'static Shortcut> {
    let wanted = Keystroke::parse(keystroke).ok()?.unparse();
    ALL.iter().filter(|s| s.id != except).find(|s| {
        s.keys(changed)
            .iter()
            .any(|k| Keystroke::parse(k).is_ok_and(|k| k.unparse() == wanted))
    })
}

/// The keys of a keystroke, one for each cap: `["⇧", "⌘", "T"]`.
pub fn caps(keystroke: &str) -> Vec<String> {
    let Ok(k) = Keystroke::parse(keystroke) else {
        return vec![keystroke.to_owned()];
    };
    let m = &k.modifiers;
    if !cfg!(target_os = "macos") {
        return words(&k);
    }
    let mut out: Vec<String> = [
        (m.control, "⌃"),
        (m.alt, "⌥"),
        (m.shift, "⇧"),
        (m.platform, "⌘"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, mark)| mark.to_owned())
    .collect();
    out.push(match k.key.as_str() {
        "tab" => "⇥".into(),
        "enter" => "↩".into(),
        "escape" => "⎋".into(),
        "backspace" => "⌫".into(),
        "delete" => "⌦".into(),
        "space" => "Space".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        key => key.to_uppercase(),
    });
    out
}

/// The caps of a keystroke written in words, as Windows names its keys:
/// `["Ctrl", "Shift", "T"]`. The Windows key is `Win`.
fn words(k: &Keystroke) -> Vec<String> {
    let m = &k.modifiers;
    let mut out: Vec<String> = [
        (m.control, "Ctrl"),
        (m.alt, "Alt"),
        (m.shift, "Shift"),
        (m.platform, "Win"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, name)| name.to_owned())
    .collect();
    out.push(match k.key.as_str() {
        "tab" => "Tab".into(),
        "enter" => "Enter".into(),
        "escape" => "Esc".into(),
        "backspace" => "Backspace".into(),
        "delete" => "Delete".into(),
        "space" => "Space".into(),
        "left" => "\u{2190}".into(),
        "right" => "\u{2192}".into(),
        "up" => "\u{2191}".into(),
        "down" => "\u{2193}".into(),
        key => key.to_uppercase(),
    });
    out
}

/// The keystroke the way text writes it: `⇧⌘T` on a Mac, `Ctrl+Shift+T` elsewhere.
pub fn text_of(keystroke: &str) -> String {
    let caps = caps(keystroke);
    if cfg!(target_os = "macos") {
        caps.concat()
    } else {
        caps.join("+")
    }
}

/// The first keystroke the shortcut `id` starts with on this system.
pub fn first_key(id: &str) -> &'static str {
    ALL.iter()
        .find(|s| s.id == id)
        .and_then(|s| s.defaults().first().copied())
        .unwrap_or("")
}

/// A keystroke the way a Mac writes it: `⇧⌘T`.
#[cfg(test)]
pub fn display(keystroke: &str) -> String {
    let Ok(k) = Keystroke::parse(keystroke) else {
        return keystroke.to_owned();
    };
    let m = &k.modifiers;
    let mut out = String::new();
    for (on, mark) in [
        (m.control, '⌃'),
        (m.alt, '⌥'),
        (m.shift, '⇧'),
        (m.platform, '⌘'),
    ] {
        if on {
            out.push(mark);
        }
    }
    out.push_str(&match k.key.as_str() {
        "tab" => "⇥".into(),
        "enter" => "↩".into(),
        "escape" => "⎋".into(),
        "backspace" => "⌫".into(),
        "delete" => "⌦".into(),
        "space" => "Space".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        key => key.to_uppercase(),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_is_a_valid_keystroke_and_no_two_shortcuts_share_one() {
        let none = Keybindings::default();
        let mut seen = std::collections::HashSet::new();
        for shortcut in &ALL {
            for key in shortcut.keys(&none) {
                let parsed = Keystroke::parse(&key).unwrap_or_else(|_| panic!("{key}"));
                assert!(seen.insert(parsed.unparse()), "{key} is used twice");
            }
        }
    }

    #[test]
    fn a_changed_key_replaces_the_defaults_and_is_found_when_taken() {
        let mut changed = Keybindings::default();
        changed.set("next_tab", "cmd-j");
        let next = ALL.iter().find(|s| s.id == "next_tab").unwrap();
        assert_eq!(next.keys(&changed), ["cmd-j"]);
        assert_eq!(
            taken_by("cmd-j", "new_tab", &changed).unwrap().id,
            "next_tab"
        );
        assert!(taken_by("cmd-j", "next_tab", &changed).is_none());
        assert_eq!(taken_by("cmd-t", "quit", &changed).unwrap().id, "new_tab");
    }

    #[test]
    fn outside_macos_keys_are_written_in_words_and_never_need_the_windows_key() {
        let words = |k: &str| super::words(&Keystroke::parse(k).unwrap());
        assert_eq!(words("ctrl-shift-t"), ["Ctrl", "Shift", "T"]);
        assert_eq!(words("ctrl-tab"), ["Ctrl", "Tab"]);
        assert_eq!(words("cmd-t"), ["Win", "T"]);
        for shortcut in ALL.iter().filter(|s| s.everywhere) {
            for key in shortcut.other {
                assert!(
                    !Keystroke::parse(key).unwrap().modifiers.platform,
                    "{} uses the Windows key",
                    shortcut.id
                );
            }
        }
    }

    #[test]
    fn a_shortcut_needs_a_modifier_and_shows_as_a_mac_writes_it() {
        assert!(record(&Keystroke::parse("t").unwrap()).is_none());
        assert!(record(&Keystroke::parse("shift-t").unwrap()).is_none());
        assert!(record(&Keystroke::parse("f5").unwrap()).is_some());
        assert_eq!(
            record(&Keystroke::parse("cmd-t").unwrap()).unwrap(),
            "cmd-t"
        );
        assert_eq!(display("cmd-shift-t"), "⇧⌘T");
        assert_eq!(display("ctrl-tab"), "⌃⇥");
    }
}
