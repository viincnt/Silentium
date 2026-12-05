//! Fitting the grid to the window: measuring a cell, and resizing the PTY.

use gpui::{Window, font, px};

use crate::terminal::view::TerminalView;
use crate::theme::{FONT_SIZE, LINE_H, MONO, PAD, TITLEBAR_H};

impl TerminalView {
    /// Measures one cell and fits the grid (and the PTY) to the window.
    pub(in crate::terminal) fn fit_to_window(&mut self, window: &Window) {
        let text_system = window.text_system();
        let font_id = text_system.resolve_font(&font(MONO));
        self.cell_w = text_system
            .advance(font_id, px(FONT_SIZE), 'm')
            .map(|s| s.width)
            .unwrap_or(px(8.4));

        let view = window.viewport_size();
        self.view_h = f32::from(view.height) - TITLEBAR_H;
        let cols = ((view.width - px(2. * PAD)) / self.cell_w).floor() as usize;
        let rows = ((view.height - px(TITLEBAR_H + 2. * PAD)) / px(LINE_H)).floor() as usize;
        self.session
            .resize(cols, rows, f32::from(self.cell_w) as u16, LINE_H as u16);
    }
}
