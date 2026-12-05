//! The terminal as a GPUI view. This file holds the state and composes the
//! element tree; the behavior is implemented in `input` and `display`.

use alacritty_terminal::event::Event;
use gpui::{Context, EventEmitter, FocusHandle, Pixels, Window, div, prelude::*, px, rgb};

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
    pub(super) reported_focus: bool,
    /// Set once the focus and window-activation observers are registered.
    pub(super) observing: bool,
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

        Self::start_blinking(cx);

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
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.observe_focus_once(window, cx);
        self.fit_to_window(window);

        self.bind_input(div(), cx)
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
