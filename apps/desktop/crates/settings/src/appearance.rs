//! What the user chose about how the window looks.

use serde::{Deserialize, Serialize};

use theme::{
    Look, Metrics, Scheme,
    builtin::{dark, light},
    scheme::Kind,
};

/// Which of the two schemes is used.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Light,
    Dark,
    /// Whichever the system is using, and it follows when that changes.
    #[default]
    System,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Font {
    pub family: String,
    pub size: f32,
    /// A multiple of the size.
    pub line_height: f32,
}

impl Default for Font {
    fn default() -> Self {
        Self {
            family: Metrics::default().font_family,
            size: Metrics::default().font_size,
            line_height: Metrics::default().line_height,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Window {
    /// 1 is solid; less lets what is behind the window show through.
    pub opacity: f32,
    /// Blurs what shows through (where the system can).
    pub blur: bool,
    /// Space between the window and the terminal, in pixels.
    pub padding: f32,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            opacity: Metrics::default().opacity,
            blur: Metrics::default().blur,
            padding: Metrics::default().pad,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub mode: Mode,
    /// The colors used in a dark window. A copy, so it can be edited freely.
    pub dark: Scheme,
    /// The colors used in a light window.
    pub light: Scheme,
    /// A code from `i18n::LANGUAGES`.
    pub language: String,
    pub font: Font,
    pub window: Window,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            mode: Mode::System,
            dark: dark(),
            light: light(),
            language: "en".into(),
            font: Font::default(),
            window: Window::default(),
        }
    }
}

pub const FONT_SIZE: (f32, f32) = (8.0, 40.0);
pub const LINE_HEIGHT: (f32, f32) = (1.0, 2.0);
pub const OPACITY: (f32, f32) = (0.2, 1.0);
pub const PADDING: (f32, f32) = (0.0, 32.0);

impl Appearance {
    /// Whether the window is dark, given what the system says.
    pub fn is_dark(&self, system_dark: bool) -> bool {
        match self.mode {
            Mode::Light => false,
            Mode::Dark => true,
            Mode::System => system_dark,
        }
    }

    /// The scheme in use.
    pub fn scheme(&self, system_dark: bool) -> &Scheme {
        if self.is_dark(system_dark) {
            &self.dark
        } else {
            &self.light
        }
    }

    /// The look these settings give.
    pub fn look(&self, system_dark: bool) -> Look {
        Look::new(
            self.scheme(system_dark),
            &Metrics {
                font_family: self.font.family.clone(),
                font_size: self.font.size,
                line_height: self.font.line_height,
                pad: self.window.padding,
                opacity: self.window.opacity,
                blur: self.window.blur,
            },
        )
    }

    /// The scheme in use, to edit.
    pub fn scheme_mut(&mut self, system_dark: bool) -> &mut Scheme {
        if self.is_dark(system_dark) {
            &mut self.dark
        } else {
            &mut self.light
        }
    }

    /// Brings every value inside what the app can draw, for a file edited by
    /// hand. The schemes keep the kind of the slot they are in.
    pub fn clamp(&mut self) {
        self.font.size = self.font.size.clamp(FONT_SIZE.0, FONT_SIZE.1);
        self.font.line_height = self.font.line_height.clamp(LINE_HEIGHT.0, LINE_HEIGHT.1);
        self.window.opacity = self.window.opacity.clamp(OPACITY.0, OPACITY.1);
        self.window.padding = self.window.padding.clamp(PADDING.0, PADDING.1);
        if self.font.family.trim().is_empty() {
            self.font.family = Font::default().family;
        }
        self.dark.kind = Kind::Dark;
        self.light.kind = Kind::Light;
    }
}

#[cfg(test)]
mod tests;
