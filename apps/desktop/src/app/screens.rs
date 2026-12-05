//! The app's own screens, shown in a tab instead of a shell.

use gpui::{IntoElement, div, prelude::*, px, rgb};

use crate::{app::Silentium, theme::MUTED};

impl Silentium {
    /// The settings screen. Empty for now.
    pub(crate) fn settings_screen(&self) -> impl IntoElement + use<> {
        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.))
            .text_color(rgb(MUTED))
            .child("Settings")
    }
}
