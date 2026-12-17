//! Minimize, maximize and close, drawn in the title bar on Windows.
//!
//! The window has no system title bar (see `main`), so the tabs and these
//! three buttons share the one bar, as in Windows Terminal. Each button is a
//! `WindowControlArea`, so Windows itself does the clicking (and shows the
//! snap layouts over the maximize button); the app only draws them.

use gpui::{Div, Stateful, Window, WindowControlArea, div, prelude::*, px, rgb};
use lucide_static_svg::Icon;
use theme::{TITLEBAR_H, ui};

/// The width of one button, as in the Windows title bar.
const BUTTON_W: f32 = 46.;
/// The red of the close button when the mouse is over it.
const CLOSE_HOVER: u32 = 0xc42b1c;

fn button(id: &'static str, area: WindowControlArea, glyph: Icon) -> Stateful<Div> {
    let close = matches!(area, WindowControlArea::Close);
    div()
        .id(id)
        .group(id)
        .window_control_area(area)
        .flex_none()
        .w(px(BUTTON_W))
        .h(px(TITLEBAR_H))
        .flex()
        .items_center()
        .justify_center()
        .hover(move |s| s.bg(rgb(if close { CLOSE_HOVER } else { ui().hover })))
        .child(ui::icon(glyph).size(px(14.)).group_hover(id, move |s| {
            s.text_color(rgb(if close { 0xffffff } else { ui().text }))
        }))
}

/// The three buttons, for the right end of the title bar.
pub fn window_controls(window: &Window) -> impl IntoElement + use<> {
    div()
        .h(px(TITLEBAR_H))
        .flex_none()
        .flex()
        .child(button("win-min", WindowControlArea::Min, Icon::Minus))
        .child(button(
            "win-max",
            WindowControlArea::Max,
            if window.is_maximized() {
                Icon::Copy
            } else {
                Icon::Square
            },
        ))
        .child(button("win-close", WindowControlArea::Close, Icon::X))
}
