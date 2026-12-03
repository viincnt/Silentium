//! The root view: window chrome (title bar, tabs) around the terminal.

use gpui::{Context, Div, Entity, Window, WindowControlArea, div, prelude::*, px, rgb};

use crate::{
    terminal::TerminalView,
    theme::{BG, BORDER, CARD, GREEN, MUTED, TEXT, TITLEBAR_H},
};

pub struct Silentium {
    pub terminal: Entity<TerminalView>,
}

impl Silentium {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            terminal: cx.new(TerminalView::new),
        }
    }

    fn icon_button(glyph: &'static str) -> Div {
        div()
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .text_color(rgb(MUTED))
            .child(glyph)
    }

    fn titlebar() -> impl IntoElement {
        let tab = div()
            .id("tab-shell")
            .h(px(34.))
            .w(px(200.))
            .px_4()
            .gap_2()
            .flex()
            .items_center()
            .rounded_t_lg()
            .bg(rgb(CARD))
            .text_sm()
            .child(div().size(px(8.)).rounded_full().bg(rgb(GREEN)))
            .child(div().flex_1().child("shell"))
            .child(div().text_color(rgb(MUTED)).child("×"));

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
            .child(tab)
            .child(Self::icon_button("+").pb_1())
            .child(Self::icon_button("⌄").pb_1())
    }
}

impl Render for Silentium {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .child(Self::titlebar())
            .child(
                div()
                    .flex_1()
                    .flex()
                    .overflow_hidden()
                    .child(self.terminal.clone()),
            )
    }
}
