//! The tab strip. Tabs shrink down to `TAB_MIN_W`; past that the strip
//! scrolls horizontally, and the active tab is kept in view.

use gpui::{
    AnyElement, Context, Div, MouseButton, MouseDownEvent, ScrollWheelEvent, Stateful, div,
    prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::{
    app::{Content, Silentium, Tab},
    theme::{CARD, GREEN, MUTED, TAB_H, TAB_MAX_W, TAB_MIN_W, TEXT},
    ui::icon_button,
};

/// What leads a tab: a green dot for a shell, an icon for a screen.
pub(super) fn marker(tab: &Tab) -> AnyElement {
    match tab.content {
        Content::Terminal(_) => div()
            .flex_none()
            .size(px(8.))
            .rounded_full()
            .bg(rgb(GREEN))
            .into_any_element(),
        Content::Settings => crate::ui::icon(Icon::Settings)
            .size(px(14.))
            .flex_none()
            .into_any_element(),
    }
}

impl Silentium {
    fn tab(&self, ix: usize, tab: &Tab, cx: &mut Context<Self>) -> Stateful<Div> {
        let active = ix == self.active;
        div()
            .id(("tab", ix))
            .h(px(TAB_H))
            .w(px(TAB_MAX_W))
            .min_w(px(TAB_MIN_W))
            .flex_shrink()
            .px_3()
            .gap_2()
            .flex()
            .items_center()
            .rounded_t_lg()
            .text_sm()
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(CARD)).text_color(rgb(TEXT)))
            .when(!active, |d| {
                d.text_color(rgb(MUTED))
                    .hover(|s| s.bg(rgb(CARD)).text_color(rgb(TEXT)))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _: &MouseDownEvent, _, cx| this.select_tab(ix, cx)),
            )
            .child(marker(tab))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .child(tab.title.clone()),
            )
            .child(
                icon_button(format!("tab-close-{ix}"), Icon::X, 22., 14.)
                    // Keep the click from also selecting the tab being closed.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| this.close_tab(ix, cx))),
            )
    }

    pub(super) fn tab_strip(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("tab-strip")
            .flex()
            .flex_shrink()
            .min_w(px(0.))
            .gap_1()
            .overflow_x_scroll()
            .track_scroll(&self.tab_scroll)
            // A plain mouse wheel only scrolls vertically; let it scroll the strip.
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let delta = ev.delta.pixel_delta(px(TAB_H));
                if delta.y.abs() > delta.x.abs() {
                    let mut offset = this.tab_scroll.offset();
                    let min = -this.tab_scroll.max_offset().width;
                    offset.x = (offset.x + delta.y).clamp(min, px(0.));
                    this.tab_scroll.set_offset(offset);
                    cx.notify();
                }
            }))
            .children(
                self.tabs
                    .iter()
                    .enumerate()
                    .map(|(ix, tab)| self.tab(ix, tab, cx)),
            )
    }
}
