//! Small widgets shared across the window: Lucide icons (from the
//! `lucide-static-svg` crate) and the buttons built from them.

use gpui::{Div, MouseButton, SharedString, Stateful, Svg, div, prelude::*, px, rgb, svg};
use lucide_static_svg::Icon;

use crate::theme::{HOVER, MUTED, TEXT};

/// A Lucide icon, served to GPUI through [`crate::assets::Assets`].
pub fn icon(icon: Icon) -> Svg {
    svg()
        .size(px(16.))
        .text_color(rgb(MUTED))
        .path(SharedString::from(icon.asset_path()))
}

/// A square icon button: a background appears on hover and the icon turns
/// white. The icon is tinted through the group because an `svg` does not
/// inherit its parent's text color.
pub fn icon_button(
    id: impl Into<SharedString>,
    glyph_icon: Icon,
    button: f32,
    glyph: f32,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    div()
        .id(id.clone())
        .group(id.clone())
        .flex_none()
        .size(px(button))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        // A press on a button must not start moving the window.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .hover(|s| s.bg(rgb(HOVER)))
        .child(
            icon(glyph_icon)
                .size(px(glyph))
                .group_hover(id, |s| s.text_color(rgb(TEXT))),
        )
}
