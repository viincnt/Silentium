//! A single-line text field. It takes typing at the end of the text,
//! Backspace, Enter, and paste: enough for a hex color or a name.

use gpui::{
    Context, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, SharedString, Window, div,
    prelude::*, px, rgb,
};

use crate::theme::{look, ui};

pub enum FieldEvent {
    /// The text changed.
    Changed,
    /// Enter was pressed.
    Submitted,
}

pub struct TextField {
    text: String,
    placeholder: SharedString,
    width: f32,
    monospace: bool,
    /// Draw the border as an error.
    pub invalid: bool,
    /// No border or background: the field sits in something that has them.
    pub bare: bool,
    pub focus: FocusHandle,
}

impl EventEmitter<FieldEvent> for TextField {}

impl TextField {
    pub fn new(
        placeholder: &'static str,
        width: f32,
        monospace: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            text: String::new(),
            placeholder: placeholder.into(),
            width,
            monospace,
            invalid: false,
            bare: false,
            focus: cx.focus_handle(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text without telling anyone.
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.text != text {
            self.text = text.to_owned();
            cx.notify();
        }
    }

    fn insert(&mut self, text: &str, cx: &mut Context<Self>) {
        let clean: String = text.chars().filter(|c| !c.is_control()).collect();
        if !clean.is_empty() {
            self.text.push_str(&clean);
            cx.emit(FieldEvent::Changed);
            cx.notify();
        }
    }

    fn key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &ev.keystroke;
        let command = key.modifiers.platform || key.modifiers.control;
        match key.key.as_str() {
            "backspace" => {
                if key.modifiers.platform || key.modifiers.alt {
                    self.text.clear();
                } else {
                    self.text.pop();
                }
                cx.emit(FieldEvent::Changed);
                cx.notify();
            }
            "enter" => cx.emit(FieldEvent::Submitted),
            "escape" => window.blur(),
            "v" if command => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.insert(text.lines().next().unwrap_or(""), cx);
                }
            }
            _ if command => {}
            _ => {
                if let Some(text) = &key.key_char {
                    self.insert(text, cx);
                }
            }
        }
        cx.stop_propagation();
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = ui();
        let focused = self.focus.is_focused(window);
        let font = look().font_family.clone();
        div()
            .id("field")
            .track_focus(&self.focus)
            .map(|s| {
                if self.width > 0. {
                    s.w(px(self.width))
                } else {
                    s.w_full()
                }
            })
            .h(px(30.))
            .flex()
            .items_center()
            .when(!self.bare, |s| {
                s.px_2().rounded_lg().bg(rgb(colors.bg)).border_1()
            })
            .text_sm()
            .cursor_text()
            .when(self.monospace, |s| s.font_family(font))
            .border_color(rgb(if self.invalid {
                look().ansi[1]
            } else if focused {
                colors.ring
            } else {
                colors.border
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, _| window.focus(&this.focus)),
            )
            .on_key_down(cx.listener(Self::key_down))
            .when(!self.text.is_empty(), |s| {
                s.child(div().child(self.text.clone()))
            })
            .when(focused, |s| {
                s.child(div().w(px(1.)).h(px(14.)).ml(px(1.)).bg(rgb(colors.text)))
            })
            // The placeholder stays while the field is empty, even with the
            // caret in it.
            .when(self.text.is_empty(), |s| {
                s.child(
                    div()
                        .when(focused, |s| s.ml(px(1.)))
                        .text_color(rgb(colors.muted))
                        .child(self.placeholder.clone()),
                )
            })
    }
}
