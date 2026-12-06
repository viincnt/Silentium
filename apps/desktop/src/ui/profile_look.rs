//! How a profile looks: its icon and its color, from the names the settings
//! keep them by.
//!
//! An icon is a Lucide glyph for the general ideas (a server, a database) or
//! a Devicon logo for a shell, a system, a language or a tool. A logo has the
//! color of its brand, used when the profile picks no color of its own.

use lucide_static_svg::Icon;

use crate::{assets::devicons::PREFIX, i18n::Msg, theme::scheme::Hex};

/// What draws an icon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Lucide(Icon),
    /// The name of a logo in `assets::devicons`.
    Devicon(&'static str),
}

/// One icon a profile can have.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    /// What the settings keep.
    pub name: &'static str,
    pub source: Source,
    /// The color of the brand, as 0xRRGGBB. `None` for a glyph that has no
    /// brand, or one whose brand is black and would vanish on a dark theme.
    pub brand: Option<u32>,
}

impl Glyph {
    /// The path GPUI loads the SVG from.
    pub fn path(&self) -> String {
        match self.source {
            Source::Lucide(icon) => icon.asset_path().to_owned(),
            Source::Devicon(name) => format!("{PREFIX}{name}.svg"),
        }
    }
}

const fn lucide(name: &'static str, icon: Icon) -> Glyph {
    Glyph {
        name,
        source: Source::Lucide(icon),
        brand: None,
    }
}

const fn logo(name: &'static str, brand: Option<u32>) -> Glyph {
    Glyph {
        name,
        source: Source::Devicon(name),
        brand,
    }
}

/// The icons the picker shows, by group, in the order it shows them. The
/// first glyph of the first group is the one a profile has by default.
pub const GROUPS: [(Msg, &[Glyph]); 4] = [
    (
        Msg::IconsGeneral,
        &[
            lucide("terminal", Icon::SquareTerminal),
            lucide("code", Icon::Code),
            lucide("server", Icon::Server),
            lucide("cloud", Icon::Cloud),
            lucide("database", Icon::Database),
            lucide("bug", Icon::Bug),
            lucide("rocket", Icon::Rocket),
            lucide("zap", Icon::Zap),
            lucide("package", Icon::Package),
            lucide("globe", Icon::Globe),
            lucide("cpu", Icon::Cpu),
        ],
    ),
    (
        Msg::IconsSystems,
        &[
            logo("bash", Some(0x4eaa25)),
            logo("zsh", None),
            logo("powershell", Some(0x5391fe)),
            logo("linux", Some(0xf5c518)),
            logo("apple", None),
            logo("windows11", Some(0x0078d4)),
            logo("ubuntu", Some(0xe95420)),
            logo("debian", Some(0xd70a53)),
            logo("archlinux", Some(0x1793d1)),
            logo("fedora", Some(0x51a2da)),
            logo("nixos", Some(0x7eb7e2)),
            logo("raspberrypi", Some(0xc51a4a)),
        ],
    ),
    (
        Msg::IconsLanguages,
        &[
            logo("python", Some(0x3776ab)),
            logo("nodejs", Some(0x5fa04e)),
            logo("javascript", Some(0xf0db4f)),
            logo("typescript", Some(0x3178c6)),
            logo("rust", Some(0xdea584)),
            logo("go", Some(0x00add8)),
            logo("ruby", Some(0xd91404)),
            logo("java", Some(0xea2d2e)),
            logo("kotlin", Some(0x7f52ff)),
            logo("swift", Some(0xf05138)),
            logo("php", Some(0x777bb3)),
            logo("elixir", Some(0x8847b9)),
            logo("haskell", Some(0x8f4e8b)),
            logo("lua", Some(0x5b6ee1)),
        ],
    ),
    (
        Msg::IconsTools,
        &[
            logo("git", Some(0xf34f29)),
            logo("github", None),
            logo("gitlab", Some(0xe24329)),
            logo("docker", Some(0x1d91e6)),
            logo("kubernetes", Some(0x326ce5)),
            logo("podman", Some(0x892ca0)),
            logo("vim", Some(0x179a33)),
            logo("neovim", Some(0x5fb950)),
            logo("vscode", Some(0x3c99d4)),
            lucide("ssh", Icon::KeyRound),
            logo("postgresql", Some(0x4169e1)),
            logo("redis", Some(0xd82c20)),
            logo("mongodb", Some(0x4faa41)),
            logo("sqlite", Some(0x0f80cc)),
            logo("terraform", Some(0x7b42bc)),
            logo("amazonwebservices", Some(0xff9900)),
            logo("googlecloud", Some(0x4285f4)),
            logo("azure", Some(0x0089d6)),
            logo("cloudflare", Some(0xf38020)),
        ],
    ),
];

/// What the color of a profile says.
pub const AUTO: &str = "";
/// The color of the text, even on a logo that has a brand.
pub const MONO: &str = "mono";

/// The colors the picker offers, beyond the automatic one, the one of the
/// text and one typed by hand: a turn of the color wheel, then a gray.
pub const PALETTE: [&str; 18] = [
    "#ef4444", "#f97316", "#f59e0b", "#eab308", "#84cc16", "#22c55e", "#10b981", "#14b8a6",
    "#06b6d4", "#0ea5e9", "#3b82f6", "#6366f1", "#8b5cf6", "#a855f7", "#d946ef", "#ec4899",
    "#f43f5e", "#94a3b8",
];

/// The glyph for a name the settings keep; the terminal for any other.
pub fn profile_icon(name: &str) -> &'static Glyph {
    all_glyphs()
        .find(|g| g.name == name)
        .unwrap_or(&GROUPS[0].1[0])
}

pub fn all_glyphs() -> impl Iterator<Item = &'static Glyph> {
    GROUPS.iter().flat_map(|(_, glyphs)| glyphs.iter())
}

/// The color a profile's icon is drawn in, as 0xRRGGBB: the one it picked,
/// or the brand of its logo, or `None` for the color of the text.
pub fn profile_color(icon: &str, color: &str) -> Option<u32> {
    match color.trim() {
        AUTO => profile_icon(icon).brand,
        MONO => None,
        hex => Hex::parse(hex)
            .map(|hex| hex.0)
            .or(profile_icon(icon).brand),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::devicons::DEVICONS;

    #[test]
    fn every_glyph_has_its_own_name_and_svg() {
        let glyphs: Vec<_> = all_glyphs().collect();
        let names: std::collections::HashSet<_> = glyphs.iter().map(|g| g.name).collect();
        let paths: std::collections::HashSet<_> = glyphs.iter().map(|g| g.path()).collect();
        assert_eq!(names.len(), glyphs.len());
        assert_eq!(paths.len(), glyphs.len());
        for glyph in &glyphs {
            if let Source::Devicon(name) = glyph.source {
                assert!(DEVICONS.iter().any(|(n, _)| *n == name), "{name}");
            }
        }
        // And no logo is embedded for nothing.
        for (name, _) in DEVICONS {
            assert!(glyphs.iter().any(|g| g.name == *name), "{name} is unused");
        }
    }

    #[test]
    fn names_kept_by_older_versions_still_draw() {
        for old in [
            "terminal", "code", "server", "cloud", "database", "git", "bug", "rocket", "zap",
            "package", "globe", "cpu",
        ] {
            assert_eq!(profile_icon(old).name, old);
        }
        assert_eq!(profile_icon("nope").name, "terminal");
    }

    #[test]
    fn a_color_is_picked_or_comes_from_the_brand() {
        assert_eq!(profile_color("terminal", "#22c55e"), Some(0x22c55e));
        assert_eq!(profile_color("terminal", AUTO), None);
        assert_eq!(profile_color("ubuntu", AUTO), Some(0xe95420));
        assert_eq!(profile_color("ubuntu", MONO), None);
        assert_eq!(profile_color("ubuntu", "#3b82f6"), Some(0x3b82f6));
        assert_eq!(profile_color("ubuntu", "nope"), Some(0xe95420));
        assert_eq!(profile_color("terminal", "nope"), None);
    }

    #[test]
    fn the_palette_parses() {
        for hex in PALETTE {
            assert!(Hex::parse(hex).is_some(), "{hex}");
        }
    }
}
