//! Text selection with the mouse: drag, double-click for a word, triple-click
//! for a line.

use alacritty_terminal::{
    index::{Column, Point, Side},
    selection::{Selection, SelectionType},
    term::viewport_to_point,
};
use gpui::{Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, px};

use crate::terminal::view::TerminalView;
use crate::theme::look;

impl TerminalView {
    /// Grid cell (and which half of it) under a window position.
    fn cell_at(&self, pos: gpui::Point<Pixels>) -> (Point, Side) {
        let (col, row) = self.viewport_cell(pos);
        let x = f32::from(pos.x - px(look().pad)).max(0.0);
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

    /// A left press starts a selection of the right kind for its click count.
    pub(super) fn start_selection(&mut self, ev: &MouseDownEvent, cx: &mut Context<Self>) {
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

    /// Dragging with the left button held extends the selection.
    pub(super) fn extend_selection(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        if ev.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let (point, side) = self.cell_at(ev.position);
        if let Some(sel) = self.session.term.lock().selection.as_mut() {
            sel.update(point, side);
            cx.notify();
        }
    }
}
