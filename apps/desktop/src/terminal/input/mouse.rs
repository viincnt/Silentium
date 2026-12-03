//! The mouse: selection (drag, double-click for a word, triple-click for a
//! line) and the wheel.

use alacritty_terminal::{
    grid::{Dimensions, Scroll},
    index::{Column, Point, Side},
    selection::{Selection, SelectionType},
    term::{TermMode, viewport_to_point},
};
use gpui::{Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, ScrollWheelEvent, px};

use super::keys::arrow_bytes;
use crate::terminal::view::TerminalView;
use crate::theme::{LINE_H, PAD, TITLEBAR_H};

impl TerminalView {
    /// Grid cell (and which half of it) under a window position.
    fn cell_at(&self, pos: gpui::Point<Pixels>) -> (Point, Side) {
        let x = f32::from(pos.x - px(PAD)).max(0.0);
        let y = f32::from(pos.y - px(TITLEBAR_H + PAD)).max(0.0);
        let cw = f32::from(self.cell_w);

        let term = self.session.term.lock();
        let col = ((x / cw) as usize).min(term.columns() - 1);
        let row = ((y / LINE_H) as usize).min(term.screen_lines() - 1);
        let side = if x % cw < cw / 2.0 {
            Side::Left
        } else {
            Side::Right
        };
        let point = viewport_to_point(term.grid().display_offset(), Point::new(row, Column(col)));
        (point, side)
    }

    pub(in crate::terminal) fn on_mouse_down(
        &mut self,
        ev: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) {
        let (point, side) = self.cell_at(ev.position);
        let kind = match ev.click_count {
            2 => SelectionType::Semantic,
            3 => SelectionType::Lines,
            _ => SelectionType::Simple,
        };
        self.session.term.lock().selection = Some(Selection::new(kind, point, side));
        cx.notify();
    }

    pub(in crate::terminal) fn on_mouse_move(
        &mut self,
        ev: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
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
