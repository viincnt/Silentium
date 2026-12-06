//! English.

use super::Msg;

pub fn text(msg: Msg) -> &'static str {
    match msg {
        // Menus.
        Msg::Settings => "Settings",
        Msg::Docs => "Docs",
        Msg::Update => "Update",
        Msg::NewTab => "New tab",
        Msg::ProfileSettings => "Profile settings",

        // Settings: pages.
        Msg::Appearance => "Appearance",
        Msg::Profiles => "Profiles",
        Msg::About => "About",
        Msg::AppearanceBlurb => "The font and colors the window is drawn with.",
        Msg::ProfilesBlurb => "How a new tab starts its shell.",
        Msg::AboutBlurb => "What this is, and what it runs on.",

        // Settings: appearance.
        Msg::TerminalFont => "Terminal font",
        Msg::Family => "Family",
        Msg::Size => "Size",
        Msg::LineHeight => "Line height",
        Msg::Padding => "Padding",
        Msg::Colors => "Colors",
        Msg::Background => "Background",
        Msg::Surface => "Surface",
        Msg::Text => "Text",
        Msg::MutedText => "Muted text",
        Msg::Accent => "Accent",
        Msg::Selection => "Selection",
        Msg::FixedNote => "These are fixed for now. They become editable with the config file.",

        // Settings: profiles.
        Msg::DefaultProfile => "Default profile",
        Msg::Shell => "Shell",
        Msg::Arguments => "Arguments",
        Msg::LoginShell => "-l (login shell)",
        Msg::StartsIn => "Starts in",
        Msg::StartsInValue => "Where the app was opened, or your home directory",
        Msg::ProfilesNote => {
            "New tabs use this profile. Your own profiles come with the config file."
        }

        // Settings: about.
        Msg::Tagline => "A terminal emulator written in Rust",
        Msg::Version => "Version",
        Msg::SystemInformation => "System Information",
        Msg::OperatingSystem => "Operating system",
        Msg::Architecture => "Architecture",
        Msg::Links => "Links",
        Msg::DocsDetail => "Read how Silentium works",
        Msg::Changelog => "Changelog",
        Msg::ChangelogDetail => "See what's new in this version",
        Msg::Open => "Open",
        Msg::Copyright => "© 2026 Silentium. Open source under MIT or Apache-2.0.",
    }
}
