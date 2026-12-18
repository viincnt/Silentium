//! Links in the grid: the one under the mouse, to open with Cmd+click. It is
//! either an OSC 8 hyperlink a program drew, or a plain `http(s)://` address
//! found in the text.

use alacritty_terminal::{
    grid::Dimensions,
    index::{Column, Line, Point},
    term::{cell::Flags, viewport_to_point},
};
use gpui::Pixels;

use crate::view::TerminalView;

const SCHEMES: [&str; 2] = ["https://", "http://"];

/// A link under the mouse, and where it is on screen.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Link {
    pub url: String,
    /// What to underline: (row, first column, one past the last column), in
    /// viewport cells. More than one when the address wraps.
    pub spans: Vec<(usize, usize, usize)>,
}

impl TerminalView {
    /// The link under a window position, if there is one.
    pub(crate) fn link_at(&self, pos: gpui::Point<Pixels>) -> Option<Link> {
        let (col, row) = self.viewport_cell(pos);
        self.link_in_cell(col, row)
    }

    /// Every link on screen, as (address, row, column) of where it starts.
    pub(crate) fn visible_links(&self) -> Vec<(String, usize, usize)> {
        let (cols, rows) = {
            let term = self.session.term.lock();
            (term.columns(), term.screen_lines())
        };
        let mut links = Vec::new();
        for row in 0..rows {
            let mut col = 0;
            while col < cols {
                match self.link_in_cell(col, row) {
                    Some(link) => {
                        let span = link.spans.iter().find(|s| s.0 == row).copied();
                        let (start, end) = span.map_or((col, col + 1), |s| (s.1, s.2));
                        // A link that wraps is on two rows: it is listed where it starts.
                        if link.spans.first().is_some_and(|s| s.0 == row || row == 0) {
                            links.push((link.url, row, start));
                        }
                        col = end.max(col + 1);
                    }
                    None => col += 1,
                }
            }
        }
        links
    }

    /// The link on the cell at (`col`, `row`) of the screen, if there is one.
    fn link_in_cell(&self, col: usize, row: usize) -> Option<Link> {
        let term = self.session.term.lock();
        let grid = term.grid();
        let offset = grid.display_offset() as i32;
        let clicked = viewport_to_point(grid.display_offset(), Point::new(row, Column(col)));
        let on_screen = |line: Line| usize::try_from(line.0 + offset).ok();

        if let Some(link) = grid[clicked].hyperlink() {
            let uri = link.uri();
            if !SCHEMES.iter().any(|scheme| uri.starts_with(scheme)) {
                return None;
            }
            // The cells of the same link, along the row.
            let same = |c: usize| {
                grid[Point::new(clicked.line, Column(c))].hyperlink() == Some(link.clone())
            };
            let (mut c0, mut c1) = (col, col + 1);
            while c0 > 0 && same(c0 - 1) {
                c0 -= 1;
            }
            while c1 < grid.columns() && same(c1) {
                c1 += 1;
            }
            return Some(Link {
                url: uri.to_owned(),
                spans: vec![(row, c0, c1)],
            });
        }

        // The text of the whole logical line, since a long address wraps.
        let last = Column(grid.columns() - 1);
        let wraps = |line: Line| grid[line][last].flags.contains(Flags::WRAPLINE);
        let mut first = clicked.line;
        while first > grid.topmost_line() && wraps(first - 1) {
            first -= 1;
        }
        let mut end = clicked.line;
        while end < grid.bottommost_line() && wraps(end) {
            end += 1;
        }

        // Each character, with the line, column and width of its cell.
        let mut chars = Vec::new();
        let mut cells = Vec::new();
        let mut at = 0;
        let mut line = first;
        while line <= end {
            for c in 0..grid.columns() {
                let cell = &grid[Point::new(line, Column(c))];
                let spacer = cell
                    .flags
                    .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER);
                if !spacer {
                    chars.push(cell.c);
                    cells.push((
                        line,
                        c,
                        if cell.flags.contains(Flags::WIDE_CHAR) {
                            2
                        } else {
                            1
                        },
                    ));
                }
                if line == clicked.line && c == col {
                    // A wide character's second half belongs to the one before it.
                    at = chars.len().saturating_sub(1);
                }
            }
            line += 1;
        }

        let (from, to, url) = url_at(&chars, at)?;
        let mut spans: Vec<(usize, usize, usize)> = Vec::new();
        for &(line, c, width) in &cells[from..to] {
            let Some(row) = on_screen(line).filter(|row| *row < grid.screen_lines()) else {
                continue;
            };
            match spans.last_mut() {
                Some(span) if span.0 == row => span.2 = c + width,
                _ => spans.push((row, c, c + width)),
            }
        }
        Some(Link { url, spans })
    }
}

/// The `http(s)` address that the character at `at` belongs to, with the
/// range of `chars` it spans. Punctuation that closes a sentence or wraps the
/// address (`.`, `)`, `>`...) is left out.
fn url_at(chars: &[char], at: usize) -> Option<(usize, usize, String)> {
    let blank = |c: char| c.is_whitespace() || c == '\0';
    if chars.get(at).is_none_or(|c| blank(*c)) {
        return None;
    }
    let mut start = at;
    while start > 0 && !blank(chars[start - 1]) {
        start -= 1;
    }
    let mut end = at + 1;
    while end < chars.len() && !blank(chars[end]) {
        end += 1;
    }
    let word: String = chars[start..end].iter().collect();
    let at_in_word = word.char_indices().map(|(i, _)| i).nth(at - start)?;

    // The last scheme that starts at or before the click.
    let from = SCHEMES
        .iter()
        .flat_map(|scheme| word.match_indices(scheme).map(|(i, _)| (i, scheme.len())))
        .filter(|(i, _)| *i <= at_in_word)
        .max_by_key(|(i, _)| *i)?;
    let rest = &word[from.0..];
    // An address never holds these; they mark where it ends.
    let rest = &rest[..rest.find(['<', '>', '"', '`']).unwrap_or(rest.len())];

    let url = trim_end(rest);
    let len = url.chars().count();
    let first = start + word[..from.0].chars().count();
    (url.len() > from.1 && first + len > at).then(|| (first, first + len, url.to_owned()))
}

/// Drops trailing punctuation, and a closing bracket nothing opened.
fn trim_end(mut url: &str) -> &str {
    loop {
        let Some(last) = url.chars().last() else {
            return url;
        };
        let unbalanced = |open: char| url.matches(last).count() > url.matches(open).count();
        let drop = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' => true,
            ')' => unbalanced('('),
            ']' => unbalanced('['),
            '}' => unbalanced('{'),
            _ => false,
        };
        if !drop {
            return url;
        }
        url = &url[..url.len() - last.len_utf8()];
    }
}

#[cfg(test)]
mod tests;
