//! Fitting the grid to the window: measuring a cell, and resizing the PTY.

use gpui::{Window, font, px};

use crate::terminal::view::TerminalView;
use crate::theme::{TITLEBAR_H, look};

impl TerminalView {
    /// Measures one cell and fits the grid (and the PTY) to the window.
    pub(in crate::terminal) fn fit_to_window(&mut self, window: &Window) {
        let look = look();
        let text_system = window.text_system();
        let font_id = text_system.resolve_font(&font(look.font_family.clone()));
        self.cell_w = text_system
            .advance(font_id, px(look.font_size), 'm')
            .map(|s| s.width)
            .unwrap_or(px(8.4));

        let view = window.viewport_size();
        self.view_h = f32::from(view.height) - TITLEBAR_H;
        let cols = ((view.width - px(2. * look.pad)) / self.cell_w).floor() as usize;
        let rows =
            ((view.height - px(TITLEBAR_H + 2. * look.pad)) / px(look.line_h)).floor() as usize;
        self.session.resize(
            cols,
            rows,
            f32::from(self.cell_w) as u16,
            look.line_h as u16,
        );
    }
}
