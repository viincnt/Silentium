//! Title bar: the tab strip, the new-tab button and the profile menu.
//!
//! - `tabs`: the strip and each tab; it scrolls when tabs do not fit
//! - `menus`: the profile menu (the chevron), and the app menu at the right

mod menus;
mod tabs;
#[cfg(target_os = "windows")]
mod window_controls;
mod window_drag;

use gpui::{
    Context, MouseButton, MouseDownEvent, Window, WindowControlArea, div, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::app::{Menu, Silentium};
use theme::{TAB_H, TITLEBAR_H, ui};
use ui::icon_button;

impl Silentium {
    pub(crate) fn titlebar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        div()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, ev: &MouseDownEvent, window, cx| {
                    window_drag::press(ev, window, cx);
                }),
            )
            .h(px(TITLEBAR_H))
            .w_full()
            .flex()
            .items_end()
            .gap_2()
            // Room for the macOS traffic lights.
            .pl(px(if cfg!(target_os = "macos") { 96. } else { 0. }))
            // On Windows the window buttons end the bar, flush with its edge.
            .pr(px(if cfg!(target_os = "windows") { 0. } else { 12. }))
            .border_b_1()
            .border_color(rgb(ui().border))
            // The parts of the bar that move the window on Windows. The drag
            // area is never the parent of the window buttons: Windows would
            // find it first, under the pointer, and take them for the bar.
            .child(
                div()
                    .w(px(if cfg!(target_os = "macos") { 0. } else { 8. }))
                    .h_full()
                    .flex_none()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(self.tab_strip(cx))
            .child(
                // Same height as the tabs, so the buttons center on them.
                div()
                    .h(px(TAB_H))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        icon_button("new-tab", Icon::Plus, 28., 16.)
                            .on_click(cx.listener(|this, _, _, cx| this.add_tab(cx))),
                    )
                    // The menu is anchored to this box, so it opens under the chevron.
                    .child(
                        div()
                            .relative()
                            .child(
                                icon_button("tab-menu", Icon::ChevronDown, 28., 16.).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.toggle_menu(Menu::Chevron, cx)
                                    }),
                                ),
                            )
                            .children(self.menu.is_shown().then(|| self.profile_menu(cx))),
                    ),
            )
            // Pushes the menu button to the far right (and still drags the window).
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .h(px(TAB_H))
                    .flex_none()
                    .flex()
                    .items_center()
                    .relative()
                    .child(
                        icon_button("app-menu", Icon::Menu, 28., 16.).on_click(
                            cx.listener(|this, _, _, cx| this.toggle_menu(Menu::App, cx)),
                        ),
                    )
                    // A dot says an update is waiting, so it is seen without
                    // opening the settings.
                    .children(self.update_on_offer().map(|_| {
                        div()
                            .absolute()
                            .top(px(5.))
                            .right(px(5.))
                            .size(px(8.))
                            .rounded_full()
                            .bg(rgb(ui().accent))
                    })),
            )
            .children(window_controls(window))
    }
}

/// The window buttons Windows needs; the other systems draw their own.
#[cfg(target_os = "windows")]
fn window_controls(window: &Window) -> Option<impl IntoElement + use<>> {
    Some(window_controls::window_controls(window))
}

#[cfg(not(target_os = "windows"))]
fn window_controls(_: &Window) -> Option<gpui::Empty> {
    None
}
