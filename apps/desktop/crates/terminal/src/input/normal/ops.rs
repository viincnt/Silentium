//! What normal mode does to the emulator, apart from keys and screen: moving
//! its vi cursor, scrolling, selecting and searching.

use alacritty_terminal::{
    event::EventListener,
    grid::{Dimensions, Scroll},
    index::{Boundary, Column, Direction, Point, Side},
    selection::{Selection, SelectionType},
    term::{Term, search::RegexSearch},
    vi_mode::ViMotion,
};

use super::keys::literal_pattern;

/// `motion`, `n` times, and the screen follows the cursor.
pub(super) fn motion<T: EventListener>(term: &mut Term<T>, motion: ViMotion, n: usize) {
    for _ in 0..n {
        term.vi_motion(motion);
    }
    let at = term.vi_mode_cursor.point;
    term.scroll_to_point(at);
}

/// The top of the history, or the bottom of the screen.
pub(super) fn go_to<T: EventListener>(term: &mut Term<T>, top: bool) {
    let line = if top {
        term.topmost_line()
    } else {
        term.bottommost_line()
    };
    term.vi_goto_point(Point::new(line, Column(0)));
}

/// Scrolls the screen by `lines` (up when positive); the cursor stays on the
/// same row of the screen.
pub(super) fn scroll_by<T: EventListener>(term: &mut Term<T>, lines: i32) {
    // Scrolling already pulls the cursor back into the screen; what is wanted
    // is the cursor where it was, so it is the old one that moves, by as much
    // as the screen did (less, at the ends of the history).
    let (before, was) = (term.vi_mode_cursor, term.grid().display_offset() as i32);
    term.scroll_display(Scroll::Delta(lines));
    let moved = term.grid().display_offset() as i32 - was;
    let cursor = before.scroll(term, moved);
    term.vi_goto_point(cursor.point);
}

/// Starts a selection of `ty` at the cursor, or changes how the one going on
/// selects. Returns whether text is being selected after it.
pub(super) fn select<T: EventListener>(
    term: &mut Term<T>,
    ty: SelectionType,
    selecting: Option<SelectionType>,
) -> Option<SelectionType> {
    if selecting == Some(ty) {
        term.selection = None;
        return None;
    }
    match term.selection.as_mut() {
        Some(selection) if selecting.is_some() => selection.ty = ty,
        _ => {
            let at = term.vi_mode_cursor.point;
            term.selection = Some(Selection::new(ty, at, Side::Left));
        }
    }
    if let Some(selection) = term.selection.as_mut() {
        selection.include_all();
    }
    Some(ty)
}

/// Moves the cursor to the next place `text` is, from where it is, forward or
/// backward, around the ends of the history. With `show`, the match is also
/// selected. Returns whether there was one.
pub(super) fn find<T: EventListener>(
    term: &mut Term<T>,
    text: &str,
    forward: bool,
    show: bool,
) -> bool {
    let Ok(mut regex) = RegexSearch::new(&literal_pattern(text)) else {
        return false;
    };
    let from = term.vi_mode_cursor.point;
    let (direction, side, origin) = if forward {
        (
            Direction::Right,
            Side::Left,
            from.add(term, Boundary::None, 1),
        )
    } else {
        (
            Direction::Left,
            Side::Right,
            from.sub(term, Boundary::None, 1),
        )
    };
    let Some(found) = term.search_next(&mut regex, origin, direction, side, None) else {
        return false;
    };
    let (start, end) = (*found.start(), *found.end());
    if show {
        term.selection = None;
    }
    term.vi_goto_point(start);
    if show {
        let mut selection = Selection::new(SelectionType::Simple, start, Side::Left);
        selection.update(end, Side::Right);
        term.selection = Some(selection);
    }
    true
}
