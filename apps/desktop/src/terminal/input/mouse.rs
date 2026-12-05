//! The mouse: selection (drag, double-click for a word, triple-click for a
//! line) and the wheel.

use alacritty_terminal::{
    grid::{Dimensions, Scroll},
    index::{Column, Point, Side},
    selection::{Selection, SelectionType},
    term::{TermMode, viewport_to_point},
};
use gpui::{
    Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    ScrollWheelEvent, px,
};

use super::{
    keys::arrow_bytes,
    report::{self, MOTION, NO_BUTTON, WHEEL_DOWN, WHEEL_UP},
};
use crate::terminal::view::TerminalView;
use crate::theme::{LINE_H, PAD, TITLEBAR_H};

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
    fn viewport_cell(&self, pos: gpui::Point<Pixels>) -> (usize, usize) {
        let x = f32::from(pos.x - px(PAD)).max(0.0);
        let y = f32::from(pos.y - px(TITLEBAR_H + PAD)).max(0.0);
        let term = self.session.term.lock();
        let col = ((x / f32::from(self.cell_w)) as usize).min(term.columns() - 1);
        let row = ((y / LINE_H) as usize).min(term.screen_lines() - 1);
        (col, row)
    }

    /// Grid cell (and which half of it) under a window position.
    fn cell_at(&self, pos: gpui::Point<Pixels>) -> (Point, Side) {
        let (col, row) = self.viewport_cell(pos);
        let x = f32::from(pos.x - px(PAD)).max(0.0);
        let cw = f32::from(self.cell_w);
        let side = if x % cw < cw / 2.0 {
            Side::Left
        } else {
            Side::Right
        };
        let term = self.session.term.lock();
        let point = viewport_to_point(term.grid().display_offset(), Point::new(row, Column(col)));
        (point, side)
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
        let (point, side) = self.cell_at(ev.position);
        let kind = match ev.click_count {
            2 => SelectionType::Semantic,
            3 => SelectionType::Lines,
            _ => SelectionType::Simple,
        };
        self.session.term.lock().selection = Some(Selection::new(kind, point, side));
        cx.notify();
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

    pub(in crate::terminal) fn on_mouse_move(
        &mut self,
        ev: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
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
        if ev.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let (point, side) = self.cell_at(ev.position);
        if let Some(sel) = self.session.term.lock().selection.as_mut() {
            sel.update(point, side);
            cx.notify();
        }
    }

    pub(in crate::terminal) fn on_scroll(&mut self, ev: &ScrollWheelEvent, cx: &mut Context<Self>) {
        self.scroll_acc += f32::from(ev.delta.pixel_delta(px(LINE_H)).y) / LINE_H;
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
