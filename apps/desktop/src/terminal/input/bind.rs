//! Connects the window's events (keys, mouse, wheel) to the terminal's handlers.

use gpui::{
    Context, InteractiveElement, KeyDownEvent, ModifiersChangedEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ScrollWheelEvent,
};

use crate::terminal::view::TerminalView;

impl TerminalView {
    /// Gives `element` keyboard focus tracking and every input handler.
    pub(in crate::terminal) fn bind_input<E: InteractiveElement>(
        &self,
        element: E,
        cx: &mut Context<Self>,
    ) -> E {
        let mut element = element
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_modifiers_changed(cx.listener(|this, ev: &ModifiersChangedEvent, _, cx| {
                this.update_link_hover(ev.modifiers, cx)
            }))
            .on_scroll_wheel(
                cx.listener(|this, ev: &ScrollWheelEvent, _, cx| this.on_scroll(ev, cx)),
            )
            .on_mouse_move(
                cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.on_mouse_move(ev, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseUpEvent, _, cx| this.on_mouse_up(ev, cx)),
            );
        for button in [MouseButton::Left, MouseButton::Middle, MouseButton::Right] {
            element = element
                .on_mouse_down(
                    button,
                    cx.listener(|this, ev: &MouseDownEvent, _, cx| this.on_mouse_down(ev, cx)),
                )
                .on_mouse_up(
                    button,
                    cx.listener(|this, ev: &MouseUpEvent, _, cx| this.on_mouse_up(ev, cx)),
                );
        }
        element
    }
}
