//! The classic themes that come with the app, and who made them.
//!
//! The palettes are the ones their authors publish for terminals (every one
//! is MIT licensed); where a published color would be invisible on the
//! scheme's own background (a black the same as it), a near one is used.
//! `THIRD_PARTY.md`, next to `Cargo.toml`, has the license notices.

use super::scheme::{Hex, Kind, Scheme};

/// Who a scheme comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Credit {
    pub project: &'static str,
    pub author: &'static str,
    pub license: &'static str,
    pub url: &'static str,
}

const DRACULA: Credit = Credit {
    project: "Dracula",
    author: "Zeno Rocha and the Dracula Theme team",
    license: "MIT",
    url: "https://draculatheme.com",
};
const ONE: Credit = Credit {
    project: "One Dark / One Light",
    author: "GitHub, from the Atom editor's One themes",
    license: "MIT",
    url: "https://github.com/atom/atom/tree/master/packages/one-dark-syntax",
};
const CATPPUCCIN: Credit = Credit {
    project: "Catppuccin",
    author: "The Catppuccin Org",
    license: "MIT",
    url: "https://catppuccin.com",
};
const NORD: Credit = Credit {
    project: "Nord",
    author: "Sven Greb (Arctic Ice Studio)",
    license: "MIT",
    url: "https://www.nordtheme.com",
};
const SOLARIZED: Credit = Credit {
    project: "Solarized",
    author: "Ethan Schoonover",
    license: "MIT",
    url: "https://ethanschoonover.com/solarized",
};
const GRUVBOX: Credit = Credit {
    project: "Gruvbox",
    author: "Pavel Pertsev (morhetz)",
    license: "MIT",
    url: "https://github.com/morhetz/gruvbox",
};
const TOKYO_NIGHT: Credit = Credit {
    project: "Tokyo Night",
    author: "enkia",
    license: "MIT",
    url: "https://github.com/enkia/tokyo-night-vscode-theme",
};

/// Every project the classic themes come from, once each.
pub const CREDITS: [Credit; 7] = [
    DRACULA,
    ONE,
    CATPPUCCIN,
    NORD,
    SOLARIZED,
    GRUVBOX,
    TOKYO_NIGHT,
];

type Palette = (u32, u32, u32, u32, [u32; 16]);

fn classic(scheme: Scheme, credit: Credit) -> Classic {
    Classic { scheme, credit }
}

fn scheme(name: &str, kind: Kind, (bg, fg, cursor, selection, ansi): Palette) -> Scheme {
    Scheme {
        name: name.into(),
        kind,
        background: Hex(bg),
        foreground: Hex(fg),
        cursor: Hex(cursor),
        selection: Hex(selection),
        ansi: ansi.map(Hex),
    }
}

/// A classic scheme, and who made it.
#[derive(Clone, Debug)]
pub struct Classic {
    pub scheme: Scheme,
    pub credit: Credit,
}

/// The families with more than one scheme. A scheme is named after its
/// family, then its flavor (`Catppuccin Mocha`); one that is alone in its
/// family is both (`Dracula`).
pub const FAMILIES: [&str; 5] = ["Silentium", "One", "Catppuccin", "Solarized", "Gruvbox"];

/// Where a scheme named `name` is in its family: (`Catppuccin`, `Mocha`).
/// A name that starts with no family is a family of its own.
pub fn family_and_flavor(name: &str) -> (&str, &str) {
    for family in FAMILIES {
        if let Some(flavor) = name.strip_prefix(family).and_then(|r| r.strip_prefix(' ')) {
            return (family, flavor);
        }
    }
    (name, name)
}

/// The classic schemes.
pub fn all() -> Vec<Classic> {
    use Kind::{Dark, Light};
    vec![
        classic(
            scheme(
                "Dracula",
                Dark,
                (
                    0x282a36,
                    0xf8f8f2,
                    0xf8f8f2,
                    0x44475a,
                    [
                        0x21222c, 0xff5555, 0x50fa7b, 0xf1fa8c, 0xbd93f9, 0xff79c6, 0x8be9fd,
                        0xf8f8f2, 0x6272a4, 0xff6e6e, 0x69ff94, 0xffffa5, 0xd6acff, 0xff92df,
                        0xa4ffff, 0xffffff,
                    ],
                ),
            ),
            DRACULA,
        ),
        classic(
            scheme(
                "One Dark",
                Dark,
                (
                    0x282c34,
                    0xabb2bf,
                    0x528bff,
                    0x3e4451,
                    [
                        0x1e2127, 0xe06c75, 0x98c379, 0xe5c07b, 0x61afef, 0xc678dd, 0x56b6c2,
                        0xabb2bf, 0x5c6370, 0xe06c75, 0x98c379, 0xe5c07b, 0x61afef, 0xc678dd,
                        0x56b6c2, 0xffffff,
                    ],
                ),
            ),
            ONE,
        ),
        classic(
            scheme(
                "One Light",
                Light,
                (
                    0xfafafa,
                    0x383a42,
                    0x526fff,
                    0xe5e5e6,
                    [
                        0x383a42, 0xe45649, 0x50a14f, 0xc18401, 0x4078f2, 0xa626a4, 0x0184bc,
                        0xa0a1a7, 0x4f525e, 0xe45649, 0x50a14f, 0xc18401, 0x4078f2, 0xa626a4,
                        0x0184bc, 0xffffff,
                    ],
                ),
            ),
            ONE,
        ),
        classic(
            scheme(
                "Catppuccin Mocha",
                Dark,
                (
                    0x1e1e2e,
                    0xcdd6f4,
                    0xf5e0dc,
                    0x45475a,
                    [
                        0x45475a, 0xf38ba8, 0xa6e3a1, 0xf9e2af, 0x89b4fa, 0xf5c2e7, 0x94e2d5,
                        0xbac2de, 0x585b70, 0xf38ba8, 0xa6e3a1, 0xf9e2af, 0x89b4fa, 0xf5c2e7,
                        0x94e2d5, 0xa6adc8,
                    ],
                ),
            ),
            CATPPUCCIN,
        ),
        classic(
            scheme(
                "Catppuccin Macchiato",
                Dark,
                (
                    0x24273a,
                    0xcad3f5,
                    0xf4dbd6,
                    0x494d64,
                    [
                        0x494d64, 0xed8796, 0xa6da95, 0xeed49f, 0x8aadf4, 0xf5bde6, 0x8bd5ca,
                        0xb8c0e0, 0x5b6078, 0xed8796, 0xa6da95, 0xeed49f, 0x8aadf4, 0xf5bde6,
                        0x8bd5ca, 0xa5adcb,
                    ],
                ),
            ),
            CATPPUCCIN,
        ),
        classic(
            scheme(
                "Catppuccin Frappé",
                Dark,
                (
                    0x303446,
                    0xc6d0f5,
                    0xf2d5cf,
                    0x51576d,
                    [
                        0x51576d, 0xe78284, 0xa6d189, 0xe5c890, 0x8caaee, 0xf4b8e4, 0x81c8be,
                        0xb5bfe2, 0x626880, 0xe78284, 0xa6d189, 0xe5c890, 0x8caaee, 0xf4b8e4,
                        0x81c8be, 0xa5adce,
                    ],
                ),
            ),
            CATPPUCCIN,
        ),
        classic(
            scheme(
                "Catppuccin Latte",
                Light,
                (
                    0xeff1f5,
                    0x4c4f69,
                    0xdc8a78,
                    0xccd0da,
                    [
                        0x5c5f77, 0xd20f39, 0x40a02b, 0xdf8e1d, 0x1e66f5, 0xea76cb, 0x179299,
                        0xacb0be, 0x6c6f85, 0xd20f39, 0x40a02b, 0xdf8e1d, 0x1e66f5, 0xea76cb,
                        0x179299, 0xbcc0cc,
                    ],
                ),
            ),
            CATPPUCCIN,
        ),
        classic(
            scheme(
                "Nord",
                Dark,
                (
                    0x2e3440,
                    0xd8dee9,
                    0xd8dee9,
                    0x434c5e,
                    [
                        0x3b4252, 0xbf616a, 0xa3be8c, 0xebcb8b, 0x81a1c1, 0xb48ead, 0x88c0d0,
                        0xe5e9f0, 0x4c566a, 0xbf616a, 0xa3be8c, 0xebcb8b, 0x81a1c1, 0xb48ead,
                        0x8fbcbb, 0xeceff4,
                    ],
                ),
            ),
            NORD,
        ),
        classic(
            scheme(
                "Solarized Dark",
                Dark,
                (
                    0x002b36,
                    0x839496,
                    0x93a1a1,
                    0x073642,
                    [
                        0x073642, 0xdc322f, 0x859900, 0xb58900, 0x268bd2, 0xd33682, 0x2aa198,
                        0xeee8d5, 0x586e75, 0xcb4b16, 0x859900, 0x657b83, 0x839496, 0x6c71c4,
                        0x93a1a1, 0xfdf6e3,
                    ],
                ),
            ),
            SOLARIZED,
        ),
        classic(
            scheme(
                "Solarized Light",
                Light,
                (
                    0xfdf6e3,
                    0x657b83,
                    0x586e75,
                    0xeee8d5,
                    [
                        0x073642, 0xdc322f, 0x859900, 0xb58900, 0x268bd2, 0xd33682, 0x2aa198,
                        0x93a1a1, 0x586e75, 0xcb4b16, 0x859900, 0x657b83, 0x268bd2, 0x6c71c4,
                        0x2aa198, 0xffffff,
                    ],
                ),
            ),
            SOLARIZED,
        ),
        classic(
            scheme(
                "Gruvbox Dark",
                Dark,
                (
                    0x282828,
                    0xebdbb2,
                    0xebdbb2,
                    0x504945,
                    [
                        0x3c3836, 0xcc241d, 0x98971a, 0xd79921, 0x458588, 0xb16286, 0x689d6a,
                        0xa89984, 0x928374, 0xfb4934, 0xb8bb26, 0xfabd2f, 0x83a598, 0xd3869b,
                        0x8ec07c, 0xebdbb2,
                    ],
                ),
            ),
            GRUVBOX,
        ),
        classic(
            scheme(
                "Gruvbox Light",
                Light,
                (
                    0xfbf1c7,
                    0x3c3836,
                    0x3c3836,
                    0xd5c4a1,
                    [
                        0x3c3836, 0xcc241d, 0x98971a, 0xd79921, 0x458588, 0xb16286, 0x689d6a,
                        0x7c6f64, 0x928374, 0x9d0006, 0x79740e, 0xb57614, 0x076678, 0x8f3f71,
                        0x427b58, 0xa89984,
                    ],
                ),
            ),
            GRUVBOX,
        ),
        classic(
            scheme(
                "Tokyo Night",
                Dark,
                (
                    0x1a1b26,
                    0xc0caf5,
                    0xc0caf5,
                    0x283457,
                    [
                        0x15161e, 0xf7768e, 0x9ece6a, 0xe0af68, 0x7aa2f7, 0xbb9af7, 0x7dcfff,
                        0xa9b1d6, 0x414868, 0xf7768e, 0x9ece6a, 0xe0af68, 0x7aa2f7, 0xbb9af7,
                        0x7dcfff, 0xc0caf5,
                    ],
                ),
            ),
            TOKYO_NIGHT,
        ),
    ]
}

#[cfg(test)]
mod tests;
