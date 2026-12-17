//! A row of options of which one is picked: a few flavors, a few sizes.

use gpui::{Context, ElementId, IntoElement, SharedString, div, prelude::*, px, rgb};

use super::PickHandler;
use theme::ui;

/// `options` side by side in one rounded track; `selected` stands out.
/// `pick` is told the index pressed.
pub fn segmented<V: 'static>(
    id: &'static str,
    options: Vec<SharedString>,
    selected: usize,
    pick: PickHandler<V>,
    cx: &mut Context<V>,
) -> impl IntoElement + use<V> {
    let colors = ui();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded_lg()
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.bg))
        .children(options.into_iter().enumerate().map(|(ix, label)| {
            let on = ix == selected;
            let pick = pick.clone();
            div()
                .id(ElementId::from(SharedString::from(format!("{id}-{ix}"))))
                .h(px(26.))
                .px_3()
                .flex()
                .items_center()
                .rounded_md()
                .text_sm()
                .cursor_pointer()
                .text_color(rgb(if on { colors.text } else { colors.muted }))
                .when(on, |s| s.bg(rgb(colors.hover)))
                .when(!on, |s| {
                    s.hover(|s| s.bg(rgb(colors.card)).text_color(rgb(colors.text)))
                })
                .on_click(cx.listener(move |this, _, window, cx| pick(this, ix, window, cx)))
                .child(label)
        }))
}
