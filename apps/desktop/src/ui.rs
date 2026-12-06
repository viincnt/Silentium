//! Small widgets shared across the window: Lucide icons (from the
//! `lucide-static-svg` crate) and the buttons built from them.

mod dropdown;
mod profile_look;
mod slider;
mod stepper;
mod switch;
mod text_field;

pub use dropdown::{Dropdown, DropdownState, close_dropdown, dropdown};
pub use profile_look::{AUTO, GROUPS, Glyph, MONO, PALETTE, profile_color, profile_icon};
pub use slider::{slider, slider_fraction};
pub use stepper::stepper;
pub use switch::switch;
pub use text_field::{FieldEvent, TextField};

use std::rc::Rc;

use gpui::{
    Context, Div, MouseButton, SharedString, Stateful, Svg, Window, div, prelude::*, px, rgb, svg,
};
use lucide_static_svg::Icon;

use crate::theme::ui;

/// A Lucide icon, served to GPUI through [`crate::assets::Assets`].
pub fn icon(icon: Icon) -> Svg {
    svg()
        .size(px(16.))
        .text_color(rgb(ui().muted))
        .path(SharedString::from(icon.asset_path()))
}

/// An SVG by its asset path, drawn in one color like [`icon`].
pub fn glyph(glyph: &Glyph) -> Svg {
    svg()
        .size(px(16.))
        .text_color(rgb(ui().muted))
        .path(SharedString::from(glyph.path()))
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
        .hover(|s| s.bg(rgb(ui().hover)))
        .child(
            icon(glyph_icon)
                .size(px(glyph))
                .group_hover(id, |s| s.text_color(rgb(ui().text))),
        )
}

use crate::app::Silentium;

/// What a widget does when it is used: it gets the view and may change it.
pub type Handler = Rc<dyn Fn(&mut Silentium, &mut Window, &mut Context<Silentium>)>;
/// Like [`Handler`], told which of the widget's options was picked.
pub type PickHandler = Rc<dyn Fn(&mut Silentium, usize, &mut Window, &mut Context<Silentium>)>;

/// A [`Handler`] from a closure (the closure's types are worked out here).
pub fn handler(
    f: impl Fn(&mut Silentium, &mut Window, &mut Context<Silentium>) + 'static,
) -> Handler {
    Rc::new(f)
}

/// A [`PickHandler`] from a closure.
pub fn pick_handler(
    f: impl Fn(&mut Silentium, usize, &mut Window, &mut Context<Silentium>) + 'static,
) -> PickHandler {
    Rc::new(f)
}

#[cfg(test)]
mod tests;
