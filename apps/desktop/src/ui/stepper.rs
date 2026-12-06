//! A value with a button on each side to make it smaller or larger, drawn as
//! one joined control.

use gpui::{Context, IntoElement, SharedString, div, prelude::*, px, rgb};
use lucide_static_svg::Icon;

use super::{Handler, icon};
use crate::{app::Silentium, theme::ui};

const H: f32 = 30.;

pub fn stepper(
    id: &'static str,
    value: SharedString,
    decrease: Option<Handler>,
    increase: Option<Handler>,
    cx: &mut Context<Silentium>,
) -> impl IntoElement + use<> {
    let colors = ui();
    let button = |name: &'static str, glyph: Icon, handler: Option<Handler>| {
        let on = handler.is_some();
        let id = SharedString::from(format!("{id}-{name}"));
        div()
            .id(id.clone())
            .group(id.clone())
            .w(px(H))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .when(on, |s| {
                s.cursor_pointer().hover(|s| s.bg(rgb(colors.hover)))
            })
            .when_some(handler, |s, handler| {
                s.on_click(cx.listener(move |this, _, window, cx| handler(this, window, cx)))
            })
            .child(
                icon(glyph)
                    .size(px(13.))
                    .text_color(rgb(if on { colors.muted } else { colors.border }))
                    .when(on, |s| {
                        s.group_hover(id, |s| s.text_color(rgb(colors.text)))
                    }),
            )
    };
    let divider = || div().w(px(1.)).h_full().bg(rgb(colors.border));
    div()
        .h(px(H))
        .flex()
        .flex_none()
        .items_center()
        .overflow_hidden()
        .rounded_lg()
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.bg))
        .child(button("minus", Icon::Minus, decrease))
        .child(divider())
        .child(
            div()
                .min_w(px(64.))
                .px_2()
                .flex()
                .justify_center()
                .text_sm()
                .child(value),
        )
        .child(divider())
        .child(button("plus", Icon::Plus, increase))
}
