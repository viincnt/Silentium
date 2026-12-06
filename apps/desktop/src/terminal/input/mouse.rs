//! The mouse: sends it to the program when it asked for it (reporting) and
//! otherwise to text selection; also the wheel.
//!
//! - `report`: the bytes of a mouse report
//! - `selection`: selecting text with the mouse
//! - `link`: the address under the mouse, opened with Cmd+click

mod link;
mod report;

pub(in crate::terminal) use link::Link;
mod selection;

use alacritty_terminal::{
    grid::{Dimensions, Scroll},
    term::TermMode,
};
use gpui::{
    Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    ScrollWheelEvent, px,
};

use super::keyboard::keys::arrow_bytes;
use crate::terminal::view::TerminalView;
use crate::theme::{TITLEBAR_H, look};
use report::{MOTION, NO_BUTTON, WHEEL_DOWN, WHEEL_UP};

/// The code a program expects for a button.
fn button_code(button: MouseButton) -> Option<u8> {
    match button {
        MouseButton::Left => Some(0),
        MouseButton::Middle => Some(1),
        MouseButton::Right => Some(2),
        _ => None,
    }
}

impl TerminalView {
    /// The (column, row) of the viewport cell under a window position.
    pub(super) fn viewport_cell(&self, pos: gpui::Point<Pixels>) -> (usize, usize) {
        let look = look();
        let x = f32::from(pos.x - px(look.pad)).max(0.0);
        let y = f32::from(pos.y - px(TITLEBAR_H + look.pad)).max(0.0);
        let term = self.session.term.lock();
        let col = ((x / f32::from(self.cell_w)) as usize).min(term.columns() - 1);
        let row = ((y / look.line_h) as usize).min(term.screen_lines() - 1);
        (col, row)
    }

    /// The terminal mode when the program wants mouse events. Shift gives the
    /// mouse back to the terminal, so text can still be selected.
    fn reporting(&self, modifiers: Modifiers) -> Option<TermMode> {
        let mode = *self.session.term.lock().mode();
        (report::is_reporting(mode) && !modifiers.shift).then_some(mode)
    }

    fn send_report(&mut self, mode: TermMode, code: u8, cell: (usize, usize), release: bool) {
        if let Some(bytes) = report::encode(mode, code, cell.0, cell.1, release) {
            self.session.write(bytes);
        }
    }

    pub(in crate::terminal) fn on_mouse_down(
        &mut self,
        ev: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) {
        // Cmd+click opens a link, even for programs that ask for the mouse.
        if let Some(link) = (ev.button == MouseButton::Left && ev.modifiers.platform)
            .then(|| self.link_at(ev.position))
            .flatten()
        {
            cx.open_url(&link.url);
            return;
        }
        if let Some(mode) = self.reporting(ev.modifiers) {
            let Some(button) = button_code(ev.button) else {
                return;
            };
            let code = button | report::modifier_bits(ev.modifiers.alt, ev.modifiers.control);
            let cell = self.viewport_cell(ev.position);
            self.session.term.lock().selection = None;
            self.send_report(mode, code, cell, false);
            self.mouse_held = Some(code);
            self.mouse_cell = Some(cell);
            cx.notify();
            return;
        }
        if ev.button != MouseButton::Left {
            return;
        }
        self.start_selection(ev, cx);
    }

    /// Only a release whose press was reported is reported: the program must
    /// never see a button come up that it did not see go down.
    pub(in crate::terminal) fn on_mouse_up(&mut self, ev: &MouseUpEvent, _: &mut Context<Self>) {
        let Some(code) = self.mouse_held.take() else {
            return;
        };
        let mode = *self.session.term.lock().mode();
        if report::is_reporting(mode) && button_code(ev.button).is_some() {
            let cell = self.viewport_cell(ev.position);
            self.send_report(mode, code, cell, true);
        }
    }

    /// Underlines the link under the mouse while Cmd is held, and only then.
    pub(in crate::terminal) fn update_link_hover(
        &mut self,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        let link = self
            .mouse_pos
            .filter(|_| modifiers.platform)
            .and_then(|pos| self.link_at(pos));
        if link != self.link_hover {
            self.link_hover = link;
            cx.notify();
        }
    }

    pub(in crate::terminal) fn on_mouse_move(
        &mut self,
        ev: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
        self.mouse_pos = Some(ev.position);
        self.update_link_hover(ev.modifiers, cx);
        if let Some(mode) = self.reporting(ev.modifiers) {
            let held = ev.pressed_button.and_then(button_code);
            if !report::wants_motion(mode, held.is_some()) {
                return;
            }
            let cell = self.viewport_cell(ev.position);
            if self.mouse_cell == Some(cell) {
                return; // still the same cell: nothing new to say
            }
            self.mouse_cell = Some(cell);
            let code = held.unwrap_or(NO_BUTTON)
                | MOTION
                | report::modifier_bits(ev.modifiers.alt, ev.modifiers.control);
            self.send_report(mode, code, cell, false);
            return;
        }
        self.extend_selection(ev, cx);
    }

    pub(in crate::terminal) fn on_scroll(&mut self, ev: &ScrollWheelEvent, cx: &mut Context<Self>) {
        // The text moves under the mouse; the link is found again on its next move.
        if self.link_hover.take().is_some() {
            cx.notify();
        }
        let line_h = look().line_h;
        self.scroll_acc += f32::from(ev.delta.pixel_delta(px(line_h)).y) / line_h;
        let lines = self.scroll_acc.trunc() as i32;
        if lines == 0 {
            return;
        }
        self.scroll_acc -= lines as f32;

        if let Some(mode) = self.reporting(ev.modifiers) {
            let cell = self.viewport_cell(ev.position);
            let code = if lines > 0 { WHEEL_UP } else { WHEEL_DOWN }
                | report::modifier_bits(ev.modifiers.alt, ev.modifiers.control);
            for _ in 0..lines.unsigned_abs() {
                self.send_report(mode, code, cell, false);
            }
            return;
        }

        let mut term = self.session.term.lock();
        let mode = *term.mode();
        if mode.contains(TermMode::ALT_SCREEN) && mode.contains(TermMode::ALTERNATE_SCROLL) {
            drop(term);
            for _ in 0..lines.unsigned_abs() {
                self.session.write(arrow_bytes(lines > 0));
            }
        } else {
            term.scroll_display(Scroll::Delta(lines));
            drop(term);
            cx.notify();
        }
    }
}
