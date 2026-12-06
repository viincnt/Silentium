//! Title bar: the tab strip, the new-tab button and the profile menu.
//!
//! - `tabs`: the strip and each tab; it scrolls when tabs do not fit
//! - `menus`: the profile menu (the chevron), and the app menu at the right

mod menus;
mod tabs;
mod window_drag;

pub use window_drag::{Drag, follow as follow_window_drag};

use gpui::{Context, MouseButton, MouseDownEvent, WindowControlArea, div, prelude::*, px, rgb};
use lucide_static_svg::Icon;

use crate::{
    app::Silentium,
    theme::{BORDER, TAB_H, TITLEBAR_H},
    ui::icon_button,
};

impl Silentium {
    pub(crate) fn titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .window_control_area(WindowControlArea::Drag)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, _| {
                    this.window_drag = window_drag::press(ev, window);
                }),
            )
            .h(px(TITLEBAR_H))
            .w_full()
            .flex()
            .items_end()
            .gap_2()
            .pl(px(96.)) // room for the macOS traffic lights
            .pr_3()
            .border_b_1()
            .border_color(rgb(BORDER))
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
                                        this.menu_open = !this.menu_open;
                                        this.app_menu_open = false;
                                        cx.notify();
                                    }),
                                ),
                            )
                            .children(self.menu_open.then(|| self.profile_menu(cx))),
                    ),
            )
            // Pushes the menu button to the far right (and still drags the window).
            .child(div().flex_1().min_w(px(0.)).h_full())
            .child(div().h(px(TAB_H)).flex_none().flex().items_center().child(
                icon_button("app-menu", Icon::Menu, 28., 16.).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.app_menu_open = !this.app_menu_open;
                        this.menu_open = false;
                        cx.notify();
                    },
                )),
            ))
    }
}
