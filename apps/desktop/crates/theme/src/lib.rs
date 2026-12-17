//! The look of the whole UI: layout metrics, the bundled font, and the look in
//! use (colors, font, window), which comes from the settings.
//!
//! - `scheme`: what a theme is, and its file format
//! - `builtin`: the schemes that come with the app
//! - `library`: the schemes the user saved
//! - `look`: the look in use, which every view reads
//!
//! How terminal colors map onto it lives in `terminal::display::colors`.

pub mod builtin;
pub mod classic;
pub mod family;
pub mod library;
mod look;
pub mod scheme;

use std::borrow::Cow;

use gpui::App;

pub use look::{Look, Metrics, look, set_look, ui};

/// The color of the window's background, with its opacity.
pub fn backdrop() -> gpui::Hsla {
    look().backdrop()
}
pub use scheme::Scheme;

// Layout metrics that do not depend on the settings.
pub const TITLEBAR_H: f32 = 40.0;
pub const TAB_H: f32 = 34.0;
pub const TAB_MAX_W: f32 = 200.0;
pub const TAB_MIN_W: f32 = 96.0;

/// Registers the bundled terminal font (OpenMono Nerd, SIL OFL 1.1).
pub fn load_fonts(cx: &mut App) {
    let fonts: Vec<Cow<'static, [u8]>> = [
        &include_bytes!("../../../assets/fonts/OpenMonoNerd-Regular.ttf")[..],
        &include_bytes!("../../../assets/fonts/OpenMonoNerd-Bold.ttf")[..],
        &include_bytes!("../../../assets/fonts/OpenMonoNerd-Italic.ttf")[..],
        &include_bytes!("../../../assets/fonts/OpenMonoNerd-BoldItalic.ttf")[..],
    ]
    .into_iter()
    .map(Cow::Borrowed)
    .collect();
    cx.text_system()
        .add_fonts(fonts)
        .expect("failed to load bundled fonts");
}
