//! Colors and layout metrics shared by the whole UI.

use std::borrow::Cow;

use alacritty_terminal::{
    term::color::Colors,
    vte::ansi::{Color, NamedColor, Rgb},
};
use gpui::App;

// Palette: solid graphite.
pub const BG: u32 = 0x1e2024;
pub const CARD: u32 = 0x2b2e33;
pub const BORDER: u32 = 0x33363c;
pub const TEXT: u32 = 0xd8dadf;
pub const MUTED: u32 = 0x8b8f98;
pub const GREEN: u32 = 0x8fb573;
pub const SELECTION: u32 = 0x3d4450;
pub const SCROLLBAR: u32 = 0x4a4e56;

const ANSI: [u32; 16] = [
    0x1e2024, 0xe0575b, 0x8fb573, 0xe5c07b, 0x61afef, 0xc678dd, 0x56b6c2, 0xd8dadf, // normal
    0x5c6370, 0xf06e72, 0xa5cc89, 0xf0d28f, 0x7ec0f5, 0xd78ae8, 0x6fcbd6, 0xffffff, // bright
];

// Layout metrics.
pub const MONO: &str = "OpenMono Nerd";
pub const FONT_SIZE: f32 = 14.0;
pub const LINE_H: f32 = 18.0;
pub const PAD: f32 = 12.0;
pub const TITLEBAR_H: f32 = 40.0;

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

/// Registers the bundled terminal font (OpenMono Nerd, SIL OFL 1.1).
pub fn load_fonts(cx: &mut App) {
    let fonts: Vec<Cow<'static, [u8]>> = [
        &include_bytes!("../assets/fonts/OpenMonoNerd-Regular.ttf")[..],
        &include_bytes!("../assets/fonts/OpenMonoNerd-Bold.ttf")[..],
        &include_bytes!("../assets/fonts/OpenMonoNerd-Italic.ttf")[..],
        &include_bytes!("../assets/fonts/OpenMonoNerd-BoldItalic.ttf")[..],
    ]
    .into_iter()
    .map(Cow::Borrowed)
    .collect();
    cx.text_system()
        .add_fonts(fonts)
        .expect("failed to load bundled fonts");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_range_uses_the_palette() {
        assert_eq!(indexed(0), ANSI[0]);
        assert_eq!(indexed(15), ANSI[15]);
    }

    #[test]
    fn color_cube_corners() {
        assert_eq!(indexed(16), 0x000000);
        assert_eq!(indexed(231), 0xffffff);
        assert_eq!(indexed(196), 0xff0000); // pure red in the 6x6x6 cube
    }

    #[test]
    fn grayscale_ramp() {
        assert_eq!(indexed(232), 0x080808);
        assert_eq!(indexed(255), 0xeeeeee);
    }

    #[test]
    fn resolve_variants() {
        let none = Colors::default();
        assert_eq!(
            resolve(Color::Spec(Rgb { r: 1, g: 2, b: 3 }), &none),
            0x010203
        );
        assert_eq!(resolve(Color::Indexed(1), &none), ANSI[1]);
        assert_eq!(resolve(Color::Named(NamedColor::Foreground), &none), TEXT);
        assert_eq!(resolve(Color::Named(NamedColor::Background), &none), BG);
        assert_eq!(resolve(Color::Named(NamedColor::Red), &none), ANSI[1]);
        assert_eq!(resolve(Color::Named(NamedColor::DimRed), &none), ANSI[1]);
    }

    #[test]
    fn program_overrides_win() {
        let mut colors = Colors::default();
        colors[NamedColor::Foreground] = Some(Rgb {
            r: 0xaa,
            g: 0xbb,
            b: 0xcc,
        });
        assert_eq!(
            resolve(Color::Named(NamedColor::Foreground), &colors),
            0xaabbcc
        );
    }
}
