//! Terminal colors: the ANSI palette, the 256-color cube and grayscale ramp,
//! and how a program's color request becomes a concrete color.

use alacritty_terminal::{
    term::color::Colors,
    vte::ansi::{Color, NamedColor, Rgb},
};

use crate::theme::Look;

fn rgb_u32(c: Rgb) -> u32 {
    (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32
}

fn indexed(i: usize, ansi: &[u32; 16]) -> u32 {
    match i {
        0..=15 => ansi[i],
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

/// Resolves a terminal color to 0xRRGGBB with the colors of `look`, honoring
/// palette overrides set by the running program (OSC 4/10/11).
pub fn resolve(color: Color, overrides: &Colors, look: &Look) -> u32 {
    match color {
        Color::Spec(c) => rgb_u32(c),
        Color::Indexed(i) => {
            overrides[i as usize].map_or_else(|| indexed(i as usize, &look.ansi), rgb_u32)
        }
        Color::Named(n) => {
            let i = n as usize;
            if let Some(c) = overrides[i] {
                return rgb_u32(c);
            }
            match n {
                NamedColor::Background => look.background,
                NamedColor::Foreground => look.foreground,
                NamedColor::Cursor => look.cursor,
                _ if i < 16 => look.ansi[i],
                _ if (259..=266).contains(&i) => look.ansi[i - 259],
                _ => look.foreground,
            }
        }
    }
}

#[cfg(test)]
mod tests;
