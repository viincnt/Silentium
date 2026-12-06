//! The words the UI says. `Msg` names every string the app shows; the text of
//! each lives in one file per language.
//!
//! Only English (`en.rs`) exists for now. To add a language, add a file with
//! the same `text` function, a variant in `Language`, and a line in `text_in`.

mod en;

#[derive(Clone, Copy)]
pub enum Msg {
    // Menus.
    Settings,
    Docs,
    Update,
    NewTab,
    ProfileSettings,

    // Settings: pages.
    Appearance,
    Profiles,
    About,
    AppearanceBlurb,
    ProfilesBlurb,
    AboutBlurb,

    // Settings: appearance.
    TerminalFont,
    Family,
    Size,
    LineHeight,
    Padding,
    Colors,
    Background,
    Surface,
    Text,
    MutedText,
    Accent,
    Selection,
    FixedNote,

    // Settings: profiles.
    DefaultProfile,
    Shell,
    Arguments,
    LoginShell,
    StartsIn,
    StartsInValue,
    ProfilesNote,

    // Settings: about.
    Tagline,
    Version,
    SystemInformation,
    OperatingSystem,
    Architecture,
    Links,
    DocsDetail,
    Changelog,
    ChangelogDetail,
    Open,
    Copyright,
}

#[derive(Clone, Copy)]
enum Language {
    En,
}

/// The language the UI is shown in.
const LANGUAGE: Language = Language::En;

fn text_in(language: Language, msg: Msg) -> &'static str {
    match language {
        Language::En => en::text(msg),
    }
}

/// The text for `msg` in the language of the UI.
pub fn t(msg: Msg) -> &'static str {
    text_in(LANGUAGE, msg)
}
