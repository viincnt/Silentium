//! Lucide icons (from the `lucide-static-svg` crate) and the buttons built from them.

use gpui::{Div, SharedString, Stateful, Svg, div, prelude::*, px, rgb, svg};
use lucide_static_svg::Icon;

use crate::{
    app::Silentium,
    theme::{HOVER, MUTED, TEXT},
};

impl Silentium {
    /// A Lucide icon, served to GPUI through [`crate::assets::Assets`].
    pub(super) fn icon(icon: Icon) -> Svg {
        svg()
            .size(px(16.))
            .text_color(rgb(MUTED))
            .path(SharedString::from(icon.asset_path()))
    }

    /// A square icon button: a background appears on hover and the icon turns
    /// white. The icon is tinted through the group because an `svg` does not
    /// inherit its parent's text color.
    pub(super) fn icon_button(
        id: impl Into<SharedString>,
        icon: Icon,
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
            .hover(|s| s.bg(rgb(HOVER)))
            .child(
                Self::icon(icon)
                    .size(px(glyph))
                    .group_hover(id, |s| s.text_color(rgb(TEXT))),
            )
    }
}
