//! The terminal as a GPUI view. This file holds the state and composes the
//! element tree; the behavior is implemented in `input` and `display`.

use std::time::Duration;

use alacritty_terminal::{event::Event, term::TermMode};
use gpui::{
    Context, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, ScrollWheelEvent, Window, div, prelude::*, px, rgb,
};

use super::backend::Session;
use crate::theme::{FONT_SIZE, MONO, PAD, TEXT};

/// What a terminal tells whoever owns it.
pub enum TerminalEvent {
    /// The program set a title (`Some`) or asked to reset it (`None`).
    Title(Option<String>),
    /// The shell exited.
    Exited,
}

impl EventEmitter<TerminalEvent> for TerminalView {}

const CURSOR_BLINK: Duration = Duration::from_millis(530);

pub struct TerminalView {
    pub(super) session: Session,
    pub focus: FocusHandle,
    pub(super) cell_w: Pixels,
    pub(super) scroll_acc: f32,
    /// Height of the terminal area, used to map the scrollbar to pixels.
    pub(super) view_h: f32,
    /// Text being composed by the input method (a pending accent, for example).
    pub(super) marked: Option<String>,
    /// Blink phase: whether the cursor is drawn right now.
    pub(super) cursor_on: bool,
    /// Set by input so the cursor stays solid while typing.
    pub(super) keep_cursor_on: bool,
    /// Whether the window is active and this terminal has the keyboard focus.
    pub(super) focused: bool,
    /// The last focus state a program was told about (mode 1004).
    reported_focus: bool,
    /// Set once the focus and window-activation observers are registered.
    observing: bool,
    /// The code of the mouse button a program saw go down, until it comes up.
    pub(super) mouse_held: Option<u8>,
    /// The last cell a mouse event was reported for.
    pub(super) mouse_cell: Option<(usize, usize)>,
}

impl TerminalView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (session, events) = Session::spawn(80, 24).expect("failed to spawn the shell");

        cx.spawn(async move |this, cx| {
            while let Ok(event) = events.recv().await {
                let _ = this.update(cx, |this, cx| match event {
                    Event::PtyWrite(text) => this.session.write(text.into_bytes()),
                    Event::Title(title) => cx.emit(TerminalEvent::Title(Some(title))),
                    Event::ResetTitle => cx.emit(TerminalEvent::Title(None)),
                    Event::Exit | Event::ChildExit(_) => cx.emit(TerminalEvent::Exited),
                    _ => cx.notify(),
                });
            }
        })
        .detach();

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CURSOR_BLINK).await;
                if this.update(cx, |this, cx| this.blink(cx)).is_err() {
                    break; // the view is gone
                }
            }
        })
        .detach();

        Self {
            session,
            focus: cx.focus_handle(),
            marked: None,
            cursor_on: true,
            keep_cursor_on: false,
            cell_w: px(8.4),
            scroll_acc: 0.0,
            view_h: 1.0,
            focused: false,
            reported_focus: false,
            observing: false,
            mouse_held: None,
            mouse_cell: None,
        }
    }

    /// Follows the window and keyboard focus: draws a hollow cursor while this
    /// terminal is not focused, and tells programs that asked for it (1004).
    fn sync_focus(&mut self, window: &Window, cx: &mut Context<Self>) {
        let focused = window.is_window_active() && self.focus.is_focused(window);
        if focused != self.focused {
            self.focused = focused;
            cx.notify();
        }
        if focused != self.reported_focus {
            self.reported_focus = focused;
            let wanted = self
                .session
                .term
                .lock()
                .mode()
                .contains(TermMode::FOCUS_IN_OUT);
            if wanted {
                self.session.write(if focused {
                    &b"\x1b[I"[..]
                } else {
                    &b"\x1b[O"[..]
                });
            }
        }
    }

    fn observe_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.observing = true;
        let focus = self.focus.clone();
        cx.on_focus_in(&focus, window, |this, window, cx| {
            this.sync_focus(window, cx)
        })
        .detach();
        cx.on_focus_out(&focus, window, |this, _, window, cx| {
            this.sync_focus(window, cx)
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| this.sync_focus(window, cx))
            .detach();
        self.sync_focus(window, cx);
    }

    /// One tick of the cursor blink. Programs can ask for a steady cursor.
    fn blink(&mut self, cx: &mut Context<Self>) {
        let blinking = self.session.term.lock().cursor_style().blinking;
        let was_on = self.cursor_on;
        self.cursor_on = if !blinking || std::mem::take(&mut self.keep_cursor_on) {
            true
        } else {
            !self.cursor_on
        };
        if self.cursor_on != was_on {
            cx.notify();
        }
    }
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.observing {
            self.observe_focus(window, cx);
        }
        self.fit_to_window(window);

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_scroll_wheel(
                cx.listener(|this, ev: &ScrollWheelEvent, _, cx| this.on_scroll(ev, cx)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| this.on_mouse_down(ev, cx)),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| this.on_mouse_down(ev, cx)),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| this.on_mouse_down(ev, cx)),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseUpEvent, _, cx| this.on_mouse_up(ev, cx)),
            )
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(|this, ev: &MouseUpEvent, _, cx| this.on_mouse_up(ev, cx)),
            )
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|this, ev: &MouseUpEvent, _, cx| this.on_mouse_up(ev, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseUpEvent, _, cx| this.on_mouse_up(ev, cx)),
            )
            .on_mouse_move(
                cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.on_mouse_move(ev, cx)),
            )
            .relative()
            .flex_1()
            .h_full()
            .p(px(PAD))
            .flex()
            .flex_col()
            .overflow_hidden()
            .font_family(MONO)
            .text_size(px(FONT_SIZE))
            .text_color(rgb(TEXT))
            .child(self.grid())
            .child(self.input_method(cx))
            .child(self.scrollbar(cx))
    }
}
