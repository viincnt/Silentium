//! An on/off switch.

use gpui::{Context, ElementId, IntoElement, div, prelude::*, px, rgb};

use super::Handler;
use crate::{app::Silentium, theme::ui};

pub fn switch(
    id: &'static str,
    on: bool,
    toggle: Handler,
    cx: &mut Context<Silentium>,
) -> impl IntoElement + use<> {
    let colors = ui();
    div()
        .id(ElementId::from(id))
        .flex_none()
        .w(px(38.))
        .h(px(22.))
        .p(px(2.))
        .flex()
        .items_center()
        .rounded_full()
        .cursor_pointer()
        .bg(rgb(if on { colors.ring } else { colors.hover }))
        .when(on, |s| s.justify_end())
        .when(!on, |s| s.hover(|s| s.bg(rgb(colors.scrollbar))))
        .on_click(cx.listener(move |this, _, window, cx| toggle(this, window, cx)))
        .child(
            div()
                .size(px(18.))
                .rounded_full()
                .bg(gpui::white())
                .shadow_sm(),
        )
}
