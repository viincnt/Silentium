//! Keys drawn as keys: one small cap for each.

use gpui::{AnyElement, IntoElement, SharedString, div, prelude::*, px, rgb};

use theme::ui;

/// A cap for each of `keys` (`["⇧", "⌘", "T"]`).
pub fn keycaps(keys: impl IntoIterator<Item = String>) -> AnyElement {
    let colors = ui();
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .children(keys.into_iter().map(|key| {
            div()
                .min_w(px(24.))
                .h(px(24.))
                .px(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .border_1()
                .border_color(rgb(colors.border))
                // A thicker lower edge, like the side of a key.
                .border_b_2()
                .bg(rgb(colors.bg))
                .text_xs()
                .text_color(rgb(colors.text))
                .child(SharedString::from(key))
        }))
        .into_any_element()
}
