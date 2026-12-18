//! The words the UI says. `Msg` names every string the app shows; the text of
//! each lives in one file per language.
//!
//! Only English (`en.rs`) exists for now. To add a language, add a file with
//! the same `text` function, an entry in `LANGUAGES`, and an arm in `text_in`.

mod en;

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
pub const LANGUAGES: [(&str, &str); 1] = [("en", "English")];

/// The index in `LANGUAGES` of the language the UI is shown in.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// Picks the language by code; an unknown code leaves English.
pub fn set_language(code: &str) {
    let ix = LANGUAGES.iter().position(|(c, _)| *c == code).unwrap_or(0);
    CURRENT.store(ix, Ordering::Relaxed);
}

fn text_in(language: usize, msg: Msg) -> &'static str {
    // One arm per language, once there is a second one.
    let _ = language;
    en::text(msg)
}

/// The text for `msg` in the language of the UI.
pub fn t(msg: Msg) -> &'static str {
    text_in(CURRENT.load(Ordering::Relaxed), msg)
}
