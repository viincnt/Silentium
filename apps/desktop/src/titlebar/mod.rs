//! Title bar: the tab strip, the new-tab button and the "all tabs" list.
//!
//! - `tabs`: the strip and each tab; it scrolls when tabs do not fit
//! - `menu`: the list of every tab, opened by the chevron
//! - `icons`: SVG icons and the icon buttons

mod icons;
mod menu;
mod tabs;

use gpui::{Context, WindowControlArea, div, prelude::*, px, rgb};
use lucide_static_svg::Icon;

use crate::{
    app::Silentium,
    theme::{BORDER, TAB_H, TITLEBAR_H},
};

impl Silentium {
    pub(crate) fn titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .window_control_area(WindowControlArea::Drag)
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
                        Self::icon_button("new-tab", Icon::Plus, 28., 16.)
                            .on_click(cx.listener(|this, _, _, cx| this.add_tab(cx))),
                    )
                    .child(
                        Self::icon_button("tab-menu", Icon::ChevronDown, 28., 16.).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.menu_open = !this.menu_open;
                                cx.notify();
                            }),
                        ),
                    ),
            )
    }
}
