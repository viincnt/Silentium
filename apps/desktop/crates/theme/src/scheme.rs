//! A color scheme: what a theme is. Eleven numbers' worth of choice (the
//! background, text, cursor, selection and the 16 ANSI colors); everything
//! else the UI draws is derived from them in `look`.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Whether a scheme is for a dark or a light window.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Dark,
    Light,
}

/// A color as 0xRRGGBB, written as `#rrggbb` in files.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hex(pub u32);

impl Hex {
    /// Reads `#rrggbb`, `rrggbb`, `#rgb` or `rgb`.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.trim().trim_start_matches('#');
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        match digits.len() {
            6 => u32::from_str_radix(digits, 16).ok().map(Self),
            3 => {
                let wide: String = digits.chars().flat_map(|c| [c, c]).collect();
                u32::from_str_radix(&wide, 16).ok().map(Self)
            }
            _ => None,
        }
    }
}

impl std::fmt::Display for Hex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:06x}", self.0)
    }
}

impl Serialize for Hex {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        Self::parse(&text).ok_or_else(|| serde::de::Error::custom(format!("not a color: {text}")))
    }
}

/// The name of the color slots, in the order the 16 ANSI colors are kept.
pub const ANSI_NAMES: [&str; 16] = [
    "Black",
    "Red",
    "Green",
    "Yellow",
    "Blue",
    "Magenta",
    "Cyan",
    "White",
    "Bright black",
    "Bright red",
    "Bright green",
    "Bright yellow",
    "Bright blue",
    "Bright magenta",
    "Bright cyan",
    "Bright white",
];

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Scheme {
    pub name: String,
    pub kind: Kind,
    pub background: Hex,
    pub foreground: Hex,
    pub cursor: Hex,
    pub selection: Hex,
    pub ansi: [Hex; 16],
}

impl Scheme {
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).expect("a scheme is always writable")
    }

    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }
}

/// One of the colors of a scheme, to read and write it by place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Background,
    Foreground,
    Cursor,
    Selection,
    Ansi(usize),
}

impl Slot {
    /// Every slot, in the order they are listed in the editor.
    pub fn all() -> impl Iterator<Item = Slot> {
        [
            Self::Background,
            Self::Foreground,
            Self::Cursor,
            Self::Selection,
        ]
        .into_iter()
        .chain((0..16).map(Self::Ansi))
    }
}

impl Scheme {
    pub fn color(&self, slot: Slot) -> Hex {
        match slot {
            Slot::Background => self.background,
            Slot::Foreground => self.foreground,
            Slot::Cursor => self.cursor,
            Slot::Selection => self.selection,
            Slot::Ansi(i) => self.ansi[i],
        }
    }

    pub fn set_color(&mut self, slot: Slot, color: Hex) {
        match slot {
            Slot::Background => self.background = color,
            Slot::Foreground => self.foreground = color,
            Slot::Cursor => self.cursor = color,
            Slot::Selection => self.selection = color,
            Slot::Ansi(i) => self.ansi[i] = color,
        }
    }
}

/// `a` moved `t` (0 to 1) of the way to `b`, channel by channel.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let (a, b) = (((a >> shift) & 0xff) as f32, ((b >> shift) & 0xff) as f32);
        ((a + (b - a) * t).round() as u32).min(255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

#[cfg(test)]
mod tests;
