//! Marks: `m` and a letter remember a place, `'` and the letter goes back.
//! A place is kept as its distance from the top of the history, so it stays
//! with its text while new output comes in.

use alacritty_terminal::{
    grid::Dimensions,
    index::{Column, Line, Point},
};

use crate::view::TerminalView;

impl TerminalView {
    pub(super) fn set_mark(&mut self, letter: char) {
        let term = self.session.term.lock();
        let at = term.vi_mode_cursor.point;
        let history = (term.total_lines() - term.screen_lines()) as i32;
        let place = (at.line.0 + history, at.column.0);
        drop(term);
        if let Some(normal) = self.normal.as_mut() {
            normal.marks.insert(letter, place);
        }
    }

    pub(super) fn jump_to_mark(&mut self, letter: char) {
        let Some(&(from_top, column)) = self.normal.as_ref().and_then(|n| n.marks.get(&letter))
        else {
            return;
        };
        let mut term = self.session.term.lock();
        let history = (term.total_lines() - term.screen_lines()) as i32;
        // The history can have shrunk since: the nearest place there is.
        let line =
            Line((from_top - history).clamp(term.topmost_line().0, term.bottommost_line().0));
        let column = Column(column.min(term.last_column().0));
        term.vi_goto_point(Point::new(line, column));
    }
}
