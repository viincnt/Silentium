//! Terminal colors: the ANSI palette, the 256-color cube and grayscale ramp,
//! and how a program's color request becomes a concrete color.

use alacritty_terminal::{
    term::color::Colors,
    vte::ansi::{Color, NamedColor, Rgb},
};

use crate::theme::{BG, TEXT};

/// ANSI black must not match `BG`, or programs that draw with it (fastfetch's
/// color bar, status lines) show an invisible block.
const ANSI: [u32; 16] = [
    0x000000, 0xe0575b, 0x8fb573, 0xe5c07b, 0x61afef, 0xc678dd, 0x56b6c2, 0xd8dadf, // normal
    0x5c6370, 0xf06e72, 0xa5cc89, 0xf0d28f, 0x7ec0f5, 0xd78ae8, 0x6fcbd6, 0xffffff, // bright
];

fn rgb_u32(c: Rgb) -> u32 {
    (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32
}

fn indexed(i: usize) -> u32 {
    match i {
        0..=15 => ANSI[i],
        16..=231 => {
            let i = i - 16;
            let level = |n: usize| if n == 0 { 0 } else { 55 + 40 * n as u32 };
            level(i / 36) << 16 | level(i / 6 % 6) << 8 | level(i % 6)
        }
        _ => {
            let v = 8 + 10 * (i as u32 - 232);
            v << 16 | v << 8 | v
        }
    }
}

/// Resolves a terminal color to 0xRRGGBB, honoring palette overrides set by
/// the running program (OSC 4/10/11).
pub fn resolve(color: Color, overrides: &Colors) -> u32 {
    match color {
        Color::Spec(c) => rgb_u32(c),
        Color::Indexed(i) => overrides[i as usize].map_or_else(|| indexed(i as usize), rgb_u32),
        Color::Named(n) => {
            let i = n as usize;
            if let Some(c) = overrides[i] {
                return rgb_u32(c);
            }
            match n {
                NamedColor::Background => BG,
                NamedColor::Foreground | NamedColor::Cursor => TEXT,
                _ if i < 16 => ANSI[i],
                _ if (259..=266).contains(&i) => ANSI[i - 259],
                _ => TEXT,
            }
        }
    }
}

#[cfg(test)]
mod tests;
