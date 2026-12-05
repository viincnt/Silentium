//! The look of the whole UI: its palette, layout metrics and bundled font.
//! How terminal colors map onto it lives in `terminal::display::colors`.

use std::borrow::Cow;

use gpui::App;

// Palette: solid graphite.
pub const BG: u32 = 0x1e2024;
pub const CARD: u32 = 0x2b2e33;
pub const BORDER: u32 = 0x33363c;
pub const HOVER: u32 = 0x383b41;
pub const TEXT: u32 = 0xd8dadf;
pub const MUTED: u32 = 0x8b8f98;
pub const GREEN: u32 = 0x8fb573;
pub const SELECTION: u32 = 0x3d4450;
pub const SCROLLBAR: u32 = 0x4a4e56;

// Layout metrics.
pub const MONO: &str = "OpenMono Nerd";
pub const FONT_SIZE: f32 = 14.0;
pub const LINE_H: f32 = 18.0;
pub const PAD: f32 = 12.0;
pub const TITLEBAR_H: f32 = 40.0;
pub const TAB_H: f32 = 34.0;
pub const TAB_MAX_W: f32 = 200.0;
pub const TAB_MIN_W: f32 = 96.0;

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
