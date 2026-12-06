//! The look in use: the colors of the UI and of the terminal, the font and
//! the window, worked out from the settings. Every view reads it when it
//! draws, so a change shows at once.

use std::sync::{Arc, LazyLock, RwLock};

use gpui::SharedString;

use super::scheme::{Scheme, mix};
use crate::settings::Appearance;

/// The colors of the chrome (title bar, tabs, menus, settings). All of them
/// come from the scheme: the surfaces are the background nudged toward the
/// text color, so any scheme gives a UI that matches it, light or dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ui {
    pub bg: u32,
    pub card: u32,
    pub border: u32,
    pub hover: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    /// What marks the choice in use: a ring, a switch that is on.
    pub ring: u32,
    pub selection: u32,
    pub scrollbar: u32,
}

impl Ui {
    fn of(scheme: &Scheme) -> Self {
        let (bg, text) = (scheme.background.0, scheme.foreground.0);
        Self {
            bg,
            card: mix(bg, text, 0.07),
            border: mix(bg, text, 0.11),
            hover: mix(bg, text, 0.14),
            text,
            muted: mix(bg, text, 0.59),
            accent: scheme.ansi[2].0,
            ring: scheme.ansi[4].0,
            selection: scheme.selection.0,
            scrollbar: mix(bg, text, 0.24),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Look {
    pub ui: Ui,
    /// The 16 ANSI colors.
    pub ansi: [u32; 16],
    pub foreground: u32,
    pub background: u32,
    pub cursor: u32,
    pub selection: u32,
    pub font_family: SharedString,
    pub font_size: f32,
    /// The height of a row, in pixels.
    pub line_h: f32,
    /// Space between the window and the terminal.
    pub pad: f32,
    /// How solid the window is, from 0 to 1.
    pub opacity: f32,
    pub blur: bool,
}

impl Look {
    pub fn new(appearance: &Appearance, system_dark: bool) -> Self {
        let scheme = appearance.scheme(system_dark);
        let font = &appearance.font;
        Self {
            ui: Ui::of(scheme),
            ansi: scheme.ansi.map(|c| c.0),
            foreground: scheme.foreground.0,
            background: scheme.background.0,
            cursor: scheme.cursor.0,
            selection: scheme.selection.0,
            font_family: font.family.clone().into(),
            font_size: font.size,
            line_h: (font.size * font.line_height).round(),
            pad: appearance.window.padding,
            opacity: appearance.window.opacity,
            blur: appearance.window.blur,
        }
    }

    /// The color of the window's background, with the opacity applied.
    pub fn backdrop(&self) -> gpui::Hsla {
        let color: gpui::Hsla = gpui::rgb(self.ui.bg).into();
        color.opacity(self.opacity)
    }

    /// What the window is made of: solid, or see-through (and blurred).
    pub fn window_background(&self) -> gpui::WindowBackgroundAppearance {
        match (self.translucent(), self.blur) {
            (false, _) => gpui::WindowBackgroundAppearance::Opaque,
            (true, false) => gpui::WindowBackgroundAppearance::Transparent,
            (true, true) => gpui::WindowBackgroundAppearance::Blurred,
        }
    }

    /// Whether the window lets what is behind it show through.
    pub fn translucent(&self) -> bool {
        self.opacity < 1.0
    }
}

static LOOK: LazyLock<RwLock<Arc<Look>>> =
    LazyLock::new(|| RwLock::new(Arc::new(Look::new(&Appearance::default(), true))));

/// The look in use.
pub fn look() -> Arc<Look> {
    LOOK.read().expect("the look is never poisoned").clone()
}

pub fn set_look(look: Look) {
    *LOOK.write().expect("the look is never poisoned") = Arc::new(look);
}

/// The colors of the chrome, for the views that only need those.
pub fn ui() -> Ui {
    look().ui
}

#[cfg(test)]
mod tests;
