//! English.

use super::Msg;

pub fn text(msg: Msg) -> &'static str {
    match msg {
        // Menus.
        Msg::Settings => "Settings",
        Msg::Docs => "Docs",
        Msg::Update => "Update",
        Msg::ProfileSettings => "Profile settings",

        // Settings: pages.
        Msg::Appearance => "Appearance",
        Msg::Profiles => "Profiles",
        Msg::About => "About",
        Msg::AppearanceBlurb => "Theme, colors, font and the window itself.",
        Msg::ProfilesBlurb => {
            "How a new tab starts its shell. The built-in profile runs the shell of your system."
        }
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
        Msg::BuiltIn => "Built-in",
        Msg::Custom => "Custom",
        Msg::ProfileIcon => "Icon",
        Msg::ProfileColor => "Color",
        Msg::IconsGeneral => "General",
        Msg::IconsSystems => "Shells and systems",
        Msg::IconsLanguages => "Languages",
        Msg::IconsTools => "Tools and cloud",
        Msg::ColorAuto => "Auto",
        Msg::ColorMono => "Text",
        Msg::ColorAutoNote => "Auto gives a logo the color of its brand.",
        Msg::NoCustomProfiles => "No custom profiles yet",
        Msg::EnvVars => "Environment variables",
        Msg::AddVariable => "Add variable",
        Msg::EnvNameHint => "NAME",
        Msg::EnvValueHint => "value",
        Msg::SetDefault => "Set as default",
        Msg::SetDefaultBlurb => "Use this profile when creating new tabs.",
        Msg::NewProfile => "New profile",
        Msg::NewProfileName => "Profile",
        Msg::DefaultBadge => "default",
        Msg::Duplicate => "Duplicate",
        Msg::DeleteProfile => "Delete profile",
        Msg::ProfileName => "Name",
        Msg::ProfileNameHint => "Profile name",
        Msg::Shell => "Shell",
        Msg::ShellHint => "$SHELL",
        Msg::Arguments => "Arguments",
        Msg::ArgumentsHint => "No arguments",
        Msg::StartsIn => "Starts in",
        Msg::StartsInHint => "Where the app was opened",
        Msg::ProfilesNote => {
            if cfg!(target_os = "macos") {
                "The default profile opens with Cmd+T; the others are in the chevron menu next to +."
            } else {
                "The default profile opens with Ctrl+Shift+T; the others are in the chevron menu next to +."
            }
        }
        Msg::Terminal => "Terminal",
        Msg::Scrollback => "Scrollback",
        Msg::ScrollbackBlurb => {
            "Lines kept to scroll back to, in every tab. Fewer lines use less memory."
        }
        Msg::ScrollbackOff => "Off",
        Msg::ScrollbackLines => "lines",

        // Settings: shortcuts.
        Msg::Shortcuts => "Shortcuts",
        Msg::ShortcutsBlurb => "The keys that drive the app. Click one to change it.",
        Msg::ShortcutsNote => {
            if cfg!(target_os = "macos") {
                "Press the new keys, or Esc to cancel. A shortcut needs \u{2318}, \u{2303} or \u{2325}."
            } else {
                "Press the new keys, or Esc to cancel. A shortcut needs Ctrl or Alt."
            }
        }
        Msg::PressKeys => "Press the keys\u{2026}",
        Msg::NoShortcut => "None",
        Msg::ShortcutTaken => "Another shortcut already uses those keys.",
        Msg::ShortcutNeedsModifier => {
            if cfg!(target_os = "macos") {
                "Use \u{2318}, \u{2303} or \u{2325} with the key."
            } else {
                "Use Ctrl or Alt with the key."
            }
        }
        Msg::ResetShortcut => "Reset",
        Msg::GroupTabs => "Tabs",
        Msg::GroupTerminal => "Terminal",
        Msg::GroupApp => "App",
        Msg::GroupSystem => "System",
        Msg::Or => "or",
        Msg::ResetAllShortcuts => "Reset all",
        Msg::KeyNewTab => "New tab",
        Msg::KeyCloseTab => "Close tab",
        Msg::KeyNextTab => "Next tab",
        Msg::KeyPrevTab => "Previous tab",
        Msg::KeyOpenSettings => "Open settings",
        Msg::KeyOpenAbout => "About Silentium",
        Msg::KeyOpenDocs => "Open the docs",
        Msg::KeyNormalMode => "Normal mode (vi and Vimium keys)",
        Msg::KeyDebugHud => "Show the frame counter",
        Msg::ShortcutsTabApp => "App",
        Msg::ShortcutsTabNormal => "Normal mode",
        Msg::NormalKeysNote => {
            "Keys of normal mode, which has its own on and off shortcut under App. Click one, type the keys (one or two, like gg), and wait a moment. Inside normal mode, F1 lists them."
        }
        Msg::NormalKeyTaken => "Another command already uses those keys, or starts with them.",
        Msg::NormalKeyDigit => "Numbers are for counts (5j), so a key cannot start with one.",
        Msg::NormalKeyTooLong => "A sequence can have three keys at most.",
        Msg::PressKeysThenWait => "Type the keys, then wait\u{2026}",
        Msg::KeyQuit => "Quit Silentium",
        Msg::KeyHide => "Hide Silentium",
        Msg::KeyHideOthers => "Hide other apps",

        // Settings: updates.
        Msg::Updates => "Updates",
        Msg::CheckForUpdates => "Check for updates",
        Msg::CheckAutomatically => "Check automatically",
        Msg::CheckAutomaticallyBlurb => {
            "Asks GitHub for the latest release when the app opens, and every few hours after. Only the version is sent."
        }
        Msg::UpdateChecking => "Looking for updates\u{2026}",
        Msg::UpdateUpToDate => "You have the latest version.",
        Msg::UpdateAvailable => "is available",
        Msg::UpdateInstall => "Download and install",
        Msg::UpdateDownloading => "Downloading",
        Msg::UpdateInstalling => "Installing, the app restarts when it is done\u{2026}",
        Msg::UpdateFailed => "The update did not work",
        Msg::UpdateNotes => "What is new",
        Msg::UpdateLater => "Later",
        Msg::UpdateNotifyTitle => "Update available",

        // Settings: about.
        Msg::Tagline => "A terminal emulator written in Rust",
        Msg::Version => "Version",
        Msg::SystemInformation => "System Information",
        Msg::OperatingSystem => "Operating system",
        Msg::Architecture => "Architecture",
        Msg::Links => "Links",
        Msg::Credits => "Credits",
        Msg::CreditsBlurb => {
            "The classic themes use the colors their authors published, all under the MIT license."
        }
        Msg::ColorsBy => "Colors by",
        Msg::Flavor => "Flavor",
        Msg::DocsDetail => "Read how Silentium works",
        Msg::Changelog => "Changelog",
        Msg::ChangelogDetail => "See what's new in this version",
        Msg::Open => "Open",
        Msg::Copyright => "© 2026 Silentium. Open source under MIT or Apache-2.0.",
    }
}
