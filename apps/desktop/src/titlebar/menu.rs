//! The list of every tab, opened by the chevron. It is the way to reach a tab
//! that scrolled out of the strip.

use gpui::{Context, MouseButton, MouseDownEvent, deferred, div, prelude::*, px, rgb};

use crate::{
    app::Silentium,
    theme::{BORDER, CARD, GREEN, HOVER, MUTED, TEXT, TITLEBAR_H},
};

impl Silentium {
    /// A transparent backdrop covers the window so a click anywhere else
    /// closes the list.
    pub(crate) fn tab_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let close = cx.listener(|this, _: &MouseDownEvent, _, cx| {
            this.menu_open = false;
            cx.notify();
        });

        let rows = self.tabs.iter().enumerate().map(|(ix, tab)| {
            let active = ix == self.active;
            div()
                .id(("menu-tab", ix))
                .h(px(30.))
                .px_2()
                .gap_2()
                .flex()
                .items_center()
                .rounded_md()
                .text_sm()
                .cursor_pointer()
                .text_color(rgb(if active { TEXT } else { MUTED }))
                .when(active, |d| d.bg(rgb(HOVER)))
                .hover(|s| s.bg(rgb(HOVER)).text_color(rgb(TEXT)))
                .on_click(cx.listener(move |this, _, _, cx| this.select_tab(ix, cx)))
                .child(div().flex_none().size(px(8.)).rounded_full().bg(rgb(GREEN)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .child(tab.title.clone()),
                )
        });

        deferred(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .on_mouse_down(MouseButton::Left, close)
                .child(
                    div()
                        .id("tab-menu-list")
                        .absolute()
                        .top(px(TITLEBAR_H))
                        .right(px(12.))
                        .w(px(260.))
                        .max_h(px(360.))
                        .overflow_y_scroll()
                        .p_1()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(BORDER))
                        .bg(rgb(CARD))
                        .shadow_lg()
                        // Clicks inside the list must not reach the backdrop.
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .children(rows),
                ),
        )
    }
}
