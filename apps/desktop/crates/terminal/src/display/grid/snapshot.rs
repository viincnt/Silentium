//! Reading the emulator: the visible cells, grouped into styled runs.

use alacritty_terminal::{grid::Dimensions, term::cell::Flags, vte::ansi::CursorShape};

use crate::display::colors::resolve;
use crate::view::TerminalView;
use theme::{look, scheme::mix};

/// A run of cells in one row that share the same style.
pub(super) struct Run {
    /// First column of the run.
    pub(super) col: usize,
    /// Columns the run covers (a wide character covers two).
    pub(super) cols: usize,
    /// A wide character gets a run of its own: glyphs are snapped to the cell
    /// grid by index, which only matches columns when every glyph is one cell.
    pub(super) wide: bool,
    pub(super) text: String,
    pub(super) fg: u32,
    pub(super) bg: u32,
    pub(super) bold: bool,
    pub(super) italic: bool,
    pub(super) underline: bool,
}

impl TerminalView {
    /// Groups the visible cells into styled runs, row by row.
    ///
    /// Also returns where to outline the cursor when the terminal is not
    /// focused: then it is a hollow box instead of an inverted cell.
    pub(super) fn snapshot(&self) -> (Vec<Vec<Run>>, Option<(usize, usize)>) {
        let look = look();
        // Before the lock: finding them locks the terminal too.
        let matches = self.search_matches();
        let match_bg = mix(look.background, look.cursor, 0.4);
        let term = self.session.term.lock();
        let content = term.renderable_content();
        let offset = content.display_offset as i32;
        let cursor = content.cursor;
        let mut hollow_cursor = None;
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
            let mut fg = resolve(cell.fg, content.colors, &look);
            let mut bg = resolve(cell.bg, content.colors, &look);
            if cell.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut bg);
            }
            let on_cursor =
                self.cursor_on && cell.point == cursor.point && cursor.shape != CursorShape::Hidden;
            if on_cursor && self.focused {
                (fg, bg) = (bg, look.cursor);
            } else if on_cursor {
                hollow_cursor = Some(((cell.point.line.0 + offset) as usize, cell.point.column.0));
            }
            if matches.iter().any(|m| m.contains(&cell.point)) {
                bg = match_bg;
            }
            if content.selection.is_some_and(|s| s.contains(cell.point)) {
                bg = look.selection;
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
                (ch, fg, bg, underline) = (composing, look.foreground, look.background, true);
            }

            let wide = cell.flags.contains(Flags::WIDE_CHAR);
            let width = if wide { 2 } else { 1 };
            match row.last_mut() {
                Some(r)
                    if !wide
                        && !r.wide
                        && (r.fg, r.bg, r.bold, r.italic, r.underline)
                            == (fg, bg, bold, italic, underline) =>
                {
                    r.text.push(ch);
                    r.cols += width;
                }
                _ => row.push(Run {
                    col: cell.point.column.0,
                    cols: width,
                    wide,
                    text: ch.to_string(),
                    fg,
                    bg,
                    bold,
                    italic,
                    underline,
                }),
            }
        }
        (grid, hollow_cursor)
    }
}
