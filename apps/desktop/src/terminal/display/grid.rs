//! The grid on screen: fitting it to the window, and turning the emulator's
//! cells into rows of styled text.

use alacritty_terminal::{grid::Dimensions, term::cell::Flags, vte::ansi::CursorShape};
use gpui::{Div, FontWeight, SharedString, Window, div, font, prelude::*, px, rgb};

use crate::terminal::view::TerminalView;
use crate::theme::{self, BG, FONT_SIZE, LINE_H, MONO, PAD, SELECTION, TEXT, TITLEBAR_H};

/// A run of cells in one row that share the same style.
struct Run {
    text: String,
    fg: u32,
    bg: u32,
    bold: bool,
    italic: bool,
    underline: bool,
}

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

    /// One element per visible row.
    pub(in crate::terminal) fn lines(&self) -> Vec<Div> {
        self.snapshot()
            .into_iter()
            .map(|runs| {
                div()
                    .flex()
                    .flex_none()
                    .h(px(LINE_H))
                    .children(runs.into_iter().map(|r| {
                        div()
                            .flex_none()
                            .whitespace_nowrap()
                            .text_color(rgb(r.fg))
                            .when(r.bg != BG, |d| d.bg(rgb(r.bg)))
                            .when(r.bold, |d| d.font_weight(FontWeight::BOLD))
                            .when(r.italic, |d| d.italic())
                            .when(r.underline, |d| d.underline())
                            .child(SharedString::from(r.text))
                    }))
            })
            .collect()
    }

    /// Groups the visible cells into styled runs, row by row.
    fn snapshot(&self) -> Vec<Vec<Run>> {
        let term = self.session.term.lock();
        let content = term.renderable_content();
        let offset = content.display_offset as i32;
        let cursor = content.cursor;
        let mut grid: Vec<Vec<Run>> = (0..term.screen_lines()).map(|_| Vec::new()).collect();
        // Text still being composed (a dead key's accent) is drawn at the cursor.
        let marked: Vec<char> = self.marked.as_deref().unwrap_or_default().chars().collect();

        for cell in content.display_iter {
            if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                continue;
            }
            let Some(row) = grid.get_mut((cell.point.line.0 + offset) as usize) else {
                continue;
            };
            let mut fg = theme::resolve(cell.fg, content.colors);
            let mut bg = theme::resolve(cell.bg, content.colors);
            if cell.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut bg);
            }
            if self.cursor_on && cell.point == cursor.point && cursor.shape != CursorShape::Hidden {
                std::mem::swap(&mut fg, &mut bg);
            }
            if content.selection.is_some_and(|s| s.contains(cell.point)) {
                bg = SELECTION;
            }
            let mut ch = if cell.flags.contains(Flags::HIDDEN) {
                ' '
            } else {
                cell.c
            };
            let bold = cell.flags.contains(Flags::BOLD);
            let italic = cell.flags.contains(Flags::ITALIC);
            let mut underline = cell.flags.intersects(Flags::ALL_UNDERLINES);

            if cell.point.line == cursor.point.line
                && cell.point.column >= cursor.point.column
                && let Some(&composing) = marked.get(cell.point.column.0 - cursor.point.column.0)
            {
                (ch, fg, bg, underline) = (composing, TEXT, BG, true);
            }

            match row.last_mut() {
                Some(r)
                    if (r.fg, r.bg, r.bold, r.italic, r.underline)
                        == (fg, bg, bold, italic, underline) =>
                {
                    r.text.push(ch)
                }
                _ => row.push(Run {
                    text: ch.to_string(),
                    fg,
                    bg,
                    bold,
                    italic,
                    underline,
                }),
            }
        }
        grid
    }
}
