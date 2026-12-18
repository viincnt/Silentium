//! Normal mode: the keys of vi and Vimium to move around the screen and its
//! history, search it, follow links and copy text, without the shell seeing a
//! key. It is entered and left with a shortcut of the app, and with `i`.
//!
//! - `keys`: reading a key press, the motion each key makes, hint labels
//! - `search`: the `/` and `?` prompt, and `n` and `N`
//! - `hints`: `f`, links on screen named by letters
//! - `bar`: what the mode says about itself, at the corner of the terminal
//!
//! The cursor, the motions and the selection are the emulator's own vi mode.

mod bar;
mod hints;
mod keys;
mod ops;
mod search;

use alacritty_terminal::{
    grid::{Dimensions, Scroll},
    index::Side,
    selection::{Selection, SelectionType},
    term::TermMode,
    vi_mode::ViMotion,
};
use gpui::{Context, Keystroke};

pub(crate) use hints::Hints;
use keys::{Press, motion_of, press};
pub(crate) use search::Prompt;

use crate::view::TerminalView;

/// What normal mode keeps while it is on.
#[derive(Default)]
pub(crate) struct Normal {
    /// A number typed before a motion: `5j`.
    count: Option<usize>,
    /// The first key of a two-key command: the `g` of `gg`, the `y` of `yy`.
    pending: Option<char>,
    /// How text is being selected, when it is.
    pub(super) visual: Option<SelectionType>,
    /// The selection is a search match, and goes at the next key.
    match_selected: bool,
    /// The last thing searched for, and the way it went.
    last_search: Option<(String, bool)>,
    pub(super) prompt: Option<Prompt>,
    pub(super) hints: Option<Hints>,
}

impl TerminalView {
    /// Whether normal mode is on.
    pub fn in_normal_mode(&self) -> bool {
        self.normal.is_some()
    }

    /// Turns normal mode on, or off when it is on.
    pub fn toggle_normal_mode(&mut self, cx: &mut Context<Self>) {
        if self.normal.is_some() {
            self.leave_normal();
        } else {
            let mut term = self.session.term.lock();
            term.selection = None;
            if !term.mode().contains(TermMode::VI) {
                term.toggle_vi_mode();
            }
            drop(term);
            self.normal = Some(Normal::default());
        }
        cx.notify();
    }

    fn leave_normal(&mut self) {
        let mut term = self.session.term.lock();
        term.selection = None;
        if term.mode().contains(TermMode::VI) {
            term.toggle_vi_mode();
        }
        // Back to where the typing is.
        term.scroll_display(Scroll::Bottom);
        drop(term);
        self.normal = None;
    }

    /// A key press while normal mode is on.
    pub(super) fn normal_key(&mut self, key: &Keystroke, cx: &mut Context<Self>) {
        let press = press(key);
        let Some(normal) = self.normal.as_mut() else {
            return;
        };
        if normal.hints.is_some() {
            self.hint_key(press, cx);
        } else if normal.prompt.is_some() {
            self.prompt_key(press, cx);
        } else {
            self.command(press, cx);
        }
        cx.notify();
    }

    fn command(&mut self, press: Press, cx: &mut Context<Self>) {
        let Some(normal) = self.normal.as_mut() else {
            return;
        };
        // A match found by a search is only shown until the next key.
        if std::mem::take(&mut normal.match_selected) && normal.visual.is_none() {
            self.session.term.lock().selection = None;
        }
        let Some(normal) = self.normal.as_mut() else {
            return;
        };
        let count = normal.count.take();
        let n = count.unwrap_or(1);

        match press {
            Press::Named(name) => match name.as_str() {
                "escape" => self.cancel_or_leave(cx),
                "left" => self.motion(ViMotion::Left, n),
                "right" => self.motion(ViMotion::Right, n),
                "up" => self.motion(ViMotion::Up, n),
                "down" => self.motion(ViMotion::Down, n),
                _ => {}
            },
            Press::Ctrl(c) => match c {
                'd' => self.half_page(-1, n),
                'u' => self.half_page(1, n),
                'f' => self.page(-1, n),
                'b' => self.page(1, n),
                'v' => self.toggle_visual(SelectionType::Block),
                _ => {}
            },
            Press::Char(c) => {
                if let Some(first) = normal.pending.take() {
                    return self.second_key(first, c, cx);
                }
                match c {
                    '1'..='9' => normal.count = Some(count.unwrap_or(0) * 10 + c as usize - 48),
                    // `0` goes to the start of the line, unless it is part of a number.
                    '0' if count.is_some() => normal.count = count.map(|n| n * 10),
                    'g' | 'y' if c == 'y' && normal.visual.is_some() => self.yank(cx),
                    'g' | 'y' => normal.pending = Some(c),
                    'G' => self.go_to(false),
                    'd' => self.half_page(-1, n),
                    'u' => self.half_page(1, n),
                    'v' => self.toggle_visual(SelectionType::Simple),
                    'V' => self.toggle_visual(SelectionType::Lines),
                    'f' => self.start_hints(false),
                    'F' => self.start_hints(true),
                    '/' => self.open_prompt(true),
                    '?' => self.open_prompt(false),
                    'n' => self.search_again(false, cx),
                    'N' => self.search_again(true, cx),
                    'i' => self.leave_normal(),
                    _ => {
                        if let Some(motion) = motion_of(c) {
                            self.motion(motion, n);
                        }
                    }
                }
            }
        }
    }

    /// The second key of `gg`, `yy` and `yf`.
    fn second_key(&mut self, first: char, second: char, cx: &mut Context<Self>) {
        match (first, second) {
            ('g', 'g') => self.go_to(true),
            ('y', 'y') => self.yank_line(cx),
            ('y', 'f') => self.start_hints(true),
            _ => {}
        }
    }

    /// Escape lets go of what is going on, and leaves when nothing is.
    fn cancel_or_leave(&mut self, cx: &mut Context<Self>) {
        let Some(normal) = self.normal.as_mut() else {
            return;
        };
        if normal.visual.take().is_some() {
            self.session.term.lock().selection = None;
        } else if normal.pending.take().is_none() {
            self.leave_normal();
            cx.notify();
        }
    }

    /// `motion`, `n` times, and the screen follows the cursor.
    fn motion(&mut self, motion: ViMotion, n: usize) {
        ops::motion(&mut self.session.term.lock(), motion, n);
    }

    /// The top of the history (`gg`) or the bottom of the screen (`G`).
    fn go_to(&mut self, top: bool) {
        ops::go_to(&mut self.session.term.lock(), top);
    }

    /// Half a screen, `n` times. `direction` is 1 for up and -1 for down.
    fn half_page(&mut self, direction: i32, n: usize) {
        let mut term = self.session.term.lock();
        let half = term.screen_lines() as i32 / 2;
        ops::scroll_by(&mut term, direction * half * n as i32);
    }

    fn page(&mut self, direction: i32, n: usize) {
        let mut term = self.session.term.lock();
        let rows = term.screen_lines() as i32;
        ops::scroll_by(&mut term, direction * (rows - 1).max(1) * n as i32);
    }

    /// Starts selecting with `ty`, or changes how, or stops.
    fn toggle_visual(&mut self, ty: SelectionType) {
        let Some(normal) = self.normal.as_mut() else {
            return;
        };
        let mut term = self.session.term.lock();
        normal.visual = ops::select(&mut term, ty, normal.visual);
    }

    /// Copies what is selected, and stops selecting.
    fn yank(&mut self, cx: &mut Context<Self>) {
        self.copy(cx);
        self.session.term.lock().selection = None;
        if let Some(normal) = self.normal.as_mut() {
            normal.visual = None;
        }
    }

    /// Copies the line the cursor is on.
    fn yank_line(&mut self, cx: &mut Context<Self>) {
        let mut term = self.session.term.lock();
        let at = term.vi_mode_cursor.point;
        let mut selection = Selection::new(SelectionType::Lines, at, Side::Left);
        selection.update(at, Side::Right);
        term.selection = Some(selection);
        drop(term);
        self.copy(cx);
        self.session.term.lock().selection = None;
    }
}

#[cfg(test)]
mod tests;
