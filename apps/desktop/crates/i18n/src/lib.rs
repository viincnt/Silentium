//! The words the UI says. `Msg` names every string the app shows; the text of
//! each lives in one file per language.
//!
//! English (`en.rs`), French, Portuguese (Brazil and Portugal), Spanish and
//! Italian exist. To add a language, add a file with the same `text`
//! function, an entry in `LANGUAGES`, and an arm in `text_in`.

mod en;
mod es;
mod fr;
mod it;
mod pt_br;
mod pt_pt;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    // Menus.
    Settings,
    Docs,
    Update,
    ProfileSettings,

    // Settings: pages.
    Appearance,
    Profiles,
    About,
    AppearanceBlurb,
    ProfilesBlurb,
    AboutBlurb,

    // Settings: appearance.
    Theme,
    ModeSystem,
    ModeLight,
    ModeDark,
    ColorMode,
    DarkTheme,
    LightTheme,
    Modified,
    ColorsBlurb,
    CustomizeColors,
    CustomizeColorsBlurb,
    ModeBlurb,
    DarkThemeBlurb,
    LightThemeBlurb,
    FontBlurb,
    PaddingBlurb,
    Text,
    Background,
    Foreground,
    Cursor,
    Selection,
    AnsiColors,
    SaveTheme,
    ThemeNameHint,
    Search,
    Monospace,
    OtherFonts,
    Save,
    Discard,
    Delete,
    NameTaken,
    NameEmpty,
    SaveFailed,
    Saved,
    Font,
    Size,
    LineHeight,
    Window,
    Opacity,
    OpacityNote,
    Blur,
    BlurNote,
    Padding,
    Language,
    LanguageNote,
    RestoreDefaults,
    RestoreDefaultsBlurb,
    Restore,
    Reset,

    // Settings: profiles.
    Shell,
    BuiltIn,
    Custom,
    ProfileIcon,
    ProfileColor,
    IconsGeneral,
    IconsSystems,
    IconsLanguages,
    IconsTools,
    ColorAuto,
    ColorMono,
    ColorAutoNote,
    NoCustomProfiles,
    EnvVars,
    AddVariable,
    EnvNameHint,
    EnvValueHint,
    SetDefault,
    SetDefaultBlurb,
    NewProfile,
    NewProfileName,
    DefaultBadge,
    Duplicate,
    DeleteProfile,
    ProfileName,
    ProfileNameHint,
    ShellHint,
    ArgumentsHint,
    StartsInHint,
    Arguments,
    StartsIn,
    ProfilesNote,

    // Settings: terminal, on the profiles page.
    Terminal,
    Scrollback,
    ScrollbackBlurb,
    ScrollbackOff,
    ScrollbackLines,

    // Settings: shortcuts.
    Shortcuts,
    ShortcutsBlurb,
    ShortcutsNote,
    PressKeys,
    NoShortcut,
    ShortcutTaken,
    ShortcutNeedsModifier,
    ResetShortcut,
    GroupTabs,
    GroupTerminal,
    GroupApp,
    GroupSystem,
    Or,
    ResetAllShortcuts,
    KeyNewTab,
    KeyCloseTab,
    KeyNextTab,
    KeyPrevTab,
    KeyOpenSettings,
    KeyOpenAbout,
    KeyOpenDocs,
    KeyNormalMode,
    KeyDebugHud,
    ShortcutsTabApp,
    ShortcutsTabNormal,
    NormalKeysNote,
    NormalKeyTaken,
    NormalKeyDigit,
    NormalKeyTooLong,
    PressKeysThenWait,
    KeyQuit,
    KeyHide,
    KeyHideOthers,

    // Settings: updates.
    Updates,
    CheckForUpdates,
    CheckAutomatically,
    CheckAutomaticallyBlurb,
    UpdateChecking,
    UpdateUpToDate,
    UpdateAvailable,
    UpdateInstall,
    UpdateDownloading,
    UpdateInstalling,
    UpdateFailed,
    UpdateNotes,
    UpdateLater,
    UpdateNotifyTitle,

    // Settings: about.
    Tagline,
    Version,
    SystemInformation,
    OperatingSystem,
    Architecture,
    Links,
    Credits,
    CreditsBlurb,
    ColorsBy,
    Flavor,
    DocsDetail,
    Changelog,
    ChangelogDetail,
    Open,
    Copyright,
}

use std::sync::atomic::{AtomicUsize, Ordering};

/// The languages the app speaks: a code (kept in the settings) and the name
/// of the language in that language. The order is the order of `text_in`.
pub const LANGUAGES: [(&str, &str); 6] = [
    ("en", "English"),
    ("fr", "Français"),
    ("pt-BR", "Português"),
    ("pt-PT", "Português (Portugal)"),
    ("es", "Español"),
    ("it", "Italiano"),
];

/// The index in `LANGUAGES` of the language the UI is shown in.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// Picks the language by code; an unknown code leaves English.
pub fn set_language(code: &str) {
    let ix = LANGUAGES.iter().position(|(c, _)| *c == code).unwrap_or(0);
    CURRENT.store(ix, Ordering::Relaxed);
}

fn text_in(language: usize, msg: Msg) -> &'static str {
    match language {
        1 => fr::text(msg),
        2 => pt_br::text(msg),
        3 => pt_pt::text(msg),
        4 => es::text(msg),
        5 => it::text(msg),
        _ => en::text(msg),
    }
}

/// The text for `msg` in the language of the UI.
pub fn t(msg: Msg) -> &'static str {
    text_in(CURRENT.load(Ordering::Relaxed), msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every language answers for every message, none with an empty text, and
    /// the ones that carry a key name or a shell variable keep it.
    #[test]
    fn every_language_has_every_message() {
        let all = [
            Msg::Settings,
            Msg::ShellHint,
            Msg::Copyright,
            Msg::KeyNormalMode,
            Msg::UpdateInstalling,
        ];
        for (ix, (code, _)) in LANGUAGES.iter().enumerate() {
            for msg in all {
                assert!(!text_in(ix, msg).is_empty(), "{code}");
            }
            assert_eq!(text_in(ix, Msg::ShellHint), "$SHELL");
            assert!(text_in(ix, Msg::Copyright).contains("Silentium"));
        }
    }

    #[test]
    fn a_code_picks_its_language_and_an_unknown_one_leaves_english() {
        set_language("it");
        assert_eq!(t(Msg::Open), "Apri");
        set_language("pt-PT");
        assert_eq!(t(Msg::KeyNewTab), "Novo separador");
        set_language("xx");
        assert_eq!(t(Msg::Open), "Open");
    }
}
