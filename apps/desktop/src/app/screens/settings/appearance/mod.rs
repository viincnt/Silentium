//! The Appearance page. Each section is a file; this one puts them in order
//! and holds what they share.
//!
//! - `theme`: light, dark or system as cards, and a gallery of themes
//! - `colors`: a folded editor for the colors of the theme in use
//! - `font`: family, size, line height, side by side
//! - `window`: transparency, blur, padding
//! - `language`: the language, and going back to the defaults
//!
//! Each section is a panel of rows (see `form`).

mod colors;
mod font;
mod language;
mod theme;
mod window;

use gpui::{AnyElement, Context, Window, div, prelude::*};

use crate::app::Silentium;
use ui::DropdownState;

/// Where a dropdown finds its state.
pub(super) fn dropdown_state(this: &mut Silentium) -> &mut DropdownState {
    &mut this.appearance_ui.dropdown
}

impl Silentium {
    pub(super) fn appearance_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(gpui::px(28.))
            .child(self.theme_section(window, cx))
            .child(self.font_section(cx))
            .child(self.window_section(cx))
            .child(self.language_section(cx))
            .child(self.reset_section(cx))
            .into_any_element()
    }
}
