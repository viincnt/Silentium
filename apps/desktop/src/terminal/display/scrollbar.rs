//! The scrollbar: a thumb showing where the view sits in the history, which
//! can be clicked and dragged.

use alacritty_terminal::grid::{Dimensions, Scroll};
use gpui::{
    Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, div, prelude::*, px, rgb,
};

use crate::terminal::view::TerminalView;
use crate::theme::{SCROLLBAR, TITLEBAR_H};

impl TerminalView {
    /// Thumb position and size as fractions of the track, or `None` when
    /// there is no history to scroll through.
    fn thumb(&self) -> Option<(f32, f32)> {
        let term = self.session.term.lock();
        let history = term.history_size();
        if history == 0 {
            return None;
        }
        let screen = term.screen_lines() as f32;
        let total = history as f32 + screen;
        let offset = term.grid().display_offset() as f32;
        Some(((history as f32 - offset) / total, screen / total))
    }

    /// Scrolls so the thumb is centered on window `y` (used by click and drag).
    fn scroll_to_y(&mut self, y: Pixels, cx: &mut Context<Self>) {
        let mut term = self.session.term.lock();
        let history = term.history_size() as f32;
        if history == 0.0 {
            return;
        }
        let screen = term.screen_lines() as f32;
        let total = history + screen;
        let frac = ((f32::from(y) - TITLEBAR_H) / self.view_h).clamp(0.0, 1.0);
        let top = frac - screen / total / 2.0;
        let target = (history - top * total).clamp(0.0, history);
        let current = term.grid().display_offset() as f32;
        term.scroll_display(Scroll::Delta((target - current).round() as i32));
        drop(term);
        cx.notify();
    }

    /// The 14px strip on the right edge, with the thumb inside it.
    pub(in crate::terminal) fn scrollbar(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let thumb = self.thumb().map(|(top, height)| {
            let track = self.view_h;
            div()
                .absolute()
                .right(px(3.))
                .w(px(6.))
                .top(px(top * track))
                .h(px((height * track).max(24.)))
                .rounded_full()
                .bg(rgb(SCROLLBAR))
        });

        div()
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .w(px(14.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.scroll_to_y(ev.position.y, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if ev.pressed_button == Some(MouseButton::Left) {
                    cx.stop_propagation();
                    this.scroll_to_y(ev.position.y, cx);
                }
            }))
            .children(thumb)
    }
}
