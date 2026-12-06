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
        Msg::AppearanceBlurb => "Theme, colors, font and the window itself.",
        Msg::ProfilesBlurb => "How a new tab starts its shell.",
        Msg::AboutBlurb => "What this is, and what it runs on.",

        // Settings: appearance.
        Msg::Theme => "Theme",
        Msg::ModeSystem => "System",
        Msg::ModeLight => "Light",
        Msg::ModeDark => "Dark",
        Msg::ColorMode => "Mode",
        Msg::DarkTheme => "Dark theme",
        Msg::LightTheme => "Light theme",
        Msg::Modified => "modified",
        Msg::CustomizeColors => "Customize colors",
        Msg::CustomizeColorsBlurb => {
            "Edit the colors of the theme in use, or save them as your own theme."
        }
        Msg::ModeBlurb => "Light, dark, or follow the system.",
        Msg::DarkThemeBlurb => "Used when the window is dark.",
        Msg::LightThemeBlurb => "Used when the window is light.",
        Msg::FontBlurb => "Monospace fonts fit a terminal best.",
        Msg::PaddingBlurb => "Space between the window edge and the terminal.",
        Msg::Text => "Text",
        Msg::ColorsBlurb => "Edit the colors of the theme in use. Type a hex value, like #1e2024.",
        Msg::Background => "Background",
        Msg::Foreground => "Text",
        Msg::Cursor => "Cursor",
        Msg::Selection => "Selection",
        Msg::AnsiColors => "Terminal palette",
        Msg::SaveTheme => "Save as theme",
        Msg::ThemeNameHint => "My theme",
        Msg::Search => "Search…",
        Msg::Monospace => "Monospace",
        Msg::OtherFonts => "Other fonts",
        Msg::Save => "Save",
        Msg::Discard => "Discard changes",
        Msg::Delete => "Delete theme",
        Msg::NameTaken => "That name belongs to a theme that comes with the app.",
        Msg::NameEmpty => "Give the theme a name.",
        Msg::SaveFailed => "The theme could not be written.",
        Msg::Saved => "Saved. It is in the theme lists now.",
        Msg::Font => "Font",
        Msg::Size => "Size",
        Msg::LineHeight => "Line height",
        Msg::Window => "Window",
        Msg::Opacity => "Opacity",
        Msg::OpacityNote => "Below 100% the terminal shows what is behind the window.",
        Msg::Blur => "Blur",
        Msg::BlurNote => "Blurs what shows through, where the system supports it.",
        Msg::Padding => "Padding",
        Msg::Language => "Language",
        Msg::LanguageNote => "More languages will come.",
        Msg::RestoreDefaults => "Restore defaults",
        Msg::RestoreDefaultsBlurb => {
            "Theme, colors, font, window and language go back to how they came."
        }
        Msg::Restore => "Restore",
        Msg::Reset => "Reset",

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
