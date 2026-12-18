//! Normal mode: the keys of vi and Vimium to move around the screen and its
//! history, search it, follow links and copy text, without the shell seeing a
//! key. It is entered and left with a shortcut of the app, and with `i`.
//!
//! - `commands`: what there is to do, and the keys that do each thing at first
//! - `keymap`: which key sequence runs which command, with the user's changes
//! - `keys`: reading a key press, hint labels
//! - `ops`: what the commands do to the emulator
//! - `search`: the `/` and `?` prompt, and `n` and `N`
//! - `hints`: `f`, links on screen named by letters
//! - `marks`: `m` and `'`
//! - `help`: the list of keys, shown on request
//! - `bar`: what the mode says about itself, at the corner of the terminal
//!
//! The cursor, the motions and the selection are the emulator's own vi mode.

mod bar;
mod commands;
mod help;
mod hints;
mod keymap;
mod keys;
mod marks;
mod ops;
mod search;

use std::collections::HashMap;

use alacritty_terminal::{
    grid::{Dimensions, Scroll},
    index::Side,
    selection::{Selection, SelectionType},
    term::TermMode,
    vi_mode::ViMotion,
};
use gpui::{Context, Keystroke};

pub use commands::{Cmd, NORMAL_COMMANDS, NormalCommand, NormalGroup};
pub(crate) use hints::Hints;
pub use keymap::{Keymap, normal_token, parse_sequence, sequence_caps, sequences_clash};
use keymap::{Lookup, token};
use keys::{Press, press};
pub(crate) use search::Prompt;

use crate::view::TerminalView;

/// What the key after `m` or `'` is for.
#[derive(Clone, Copy)]
enum Awaiting {
    SetMark,
    JumpMark,
}

/// What normal mode keeps while it is on.
#[derive(Default)]
pub(crate) struct Normal {
    /// A number typed before a command: `5j`.
    count: Option<usize>,
    /// The keys of a sequence typed so far: the `g` of `gg`.
    typed: Vec<String>,
    /// A command waits for a letter.
    awaiting: Option<Awaiting>,
    /// How text is being selected, when it is.
    pub(super) visual: Option<SelectionType>,
    /// The selection is a search match, and goes at the next key.
    match_selected: bool,
    /// The last thing searched for, and the way it went.
    last_search: Option<(String, bool)>,
    /// Every match of it on screen is marked, until Esc.
    pub(super) highlight: bool,
    pub(super) prompt: Option<Prompt>,
    pub(super) hints: Option<Hints>,
    /// The list of keys is on screen.
    pub(super) help: bool,
    /// Places the user named: where they are counted from the top of the
    /// history, and the column.
    marks: HashMap<char, (i32, usize)>,
}

impl TerminalView {
    /// Whether normal mode is on.
    pub fn in_normal_mode(&self) -> bool {
        self.normal.is_some()
    }

    /// Puts `keymap` in use: which keys run which command.
    pub fn set_normal_keymap(&mut self, keymap: Keymap, cx: &mut Context<Self>) {
        self.keymap = keymap;
        cx.notify();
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
        if normal.help {
            // Any key puts the list away.
            normal.help = false;
        } else if normal.hints.is_some() {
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
        // A match found by a search is only shown as selected until the next key.
        if std::mem::take(&mut normal.match_selected) && normal.visual.is_none() {
            self.session.term.lock().selection = None;
        }
        let Some(normal) = self.normal.as_mut() else {
            return;
        };

        if let Some(waiting) = normal.awaiting.take() {
            if let Press::Char(letter) = press
                && letter.is_alphabetic()
            {
                match waiting {
                    Awaiting::SetMark => self.set_mark(letter),
                    Awaiting::JumpMark => self.jump_to_mark(letter),
                }
            }
            return;
        }

        // Numbers are counts, and `0` too once one has started.
        if let Press::Char(digit @ '0'..='9') = press
            && (digit != '0' || normal.count.is_some())
            && normal.typed.is_empty()
        {
            let value = digit as usize - '0' as usize;
            normal.count = Some((normal.count.unwrap_or(0) * 10 + value).min(9999));
            return;
        }

        let Some(token) = token(&press) else {
            normal.typed.clear();
            normal.count = None;
            return;
        };
        // Esc drops a half-typed sequence before it is anything else.
        if token == "<esc>" && (!normal.typed.is_empty() || normal.count.is_some()) {
            normal.typed.clear();
            normal.count = None;
            return;
        }
        normal.typed.push(token);
        match self.keymap.lookup(&normal.typed, normal.visual.is_some()) {
            Lookup::Pending => {}
            Lookup::Nothing => {
                normal.typed.clear();
                normal.count = None;
            }
            Lookup::Run(cmd) => {
                normal.typed.clear();
                let n = normal.count.take().unwrap_or(1);
                self.run(cmd, n, cx);
            }
        }
    }

    fn run(&mut self, cmd: Cmd, n: usize, cx: &mut Context<Self>) {
        let motion = |view: &mut Self, motion| view.motion(motion, n);
        match cmd {
            Cmd::Left => motion(self, ViMotion::Left),
            Cmd::Down => motion(self, ViMotion::Down),
            Cmd::Up => motion(self, ViMotion::Up),
            Cmd::Right => motion(self, ViMotion::Right),
            Cmd::WordNext => motion(self, ViMotion::SemanticRight),
            Cmd::WordPrev => motion(self, ViMotion::SemanticLeft),
            Cmd::WordEnd => motion(self, ViMotion::SemanticRightEnd),
            Cmd::BigWordNext => motion(self, ViMotion::WordRight),
            Cmd::BigWordPrev => motion(self, ViMotion::WordLeft),
            Cmd::BigWordEnd => motion(self, ViMotion::WordRightEnd),
            Cmd::LineStart => motion(self, ViMotion::First),
            Cmd::LineFirst => motion(self, ViMotion::FirstOccupied),
            Cmd::LineEnd => motion(self, ViMotion::Last),
            Cmd::ScreenTop => motion(self, ViMotion::High),
            Cmd::ScreenMiddle => motion(self, ViMotion::Middle),
            Cmd::ScreenBottom => motion(self, ViMotion::Low),
            Cmd::ParagraphUp => motion(self, ViMotion::ParagraphUp),
            Cmd::ParagraphDown => motion(self, ViMotion::ParagraphDown),
            Cmd::Bracket => motion(self, ViMotion::Bracket),
            Cmd::Top => self.go_to(true),
            Cmd::Bottom => self.go_to(false),
            Cmd::HalfDown => self.half_page(-1, n),
            Cmd::HalfUp => self.half_page(1, n),
            Cmd::PageDown => self.page(-1, n),
            Cmd::PageUp => self.page(1, n),
            Cmd::SearchForward => self.open_prompt(true),
            Cmd::SearchBackward => self.open_prompt(false),
            Cmd::NextMatch => self.search_again(false, cx),
            Cmd::PrevMatch => self.search_again(true, cx),
            Cmd::Visual => self.toggle_visual(SelectionType::Simple),
            Cmd::VisualLine => self.toggle_visual(SelectionType::Lines),
            Cmd::VisualBlock => self.toggle_visual(SelectionType::Block),
            Cmd::Yank => self.yank(cx),
            Cmd::YankLine => self.yank_line(cx),
            Cmd::Hints => self.start_hints(false),
            Cmd::HintsCopy => self.start_hints(true),
            Cmd::SetMark => self.await_letter(Awaiting::SetMark),
            Cmd::JumpMark => self.await_letter(Awaiting::JumpMark),
            Cmd::Paste => {
                self.leave_normal();
                self.paste(cx);
            }
            Cmd::Help => {
                if let Some(normal) = self.normal.as_mut() {
                    normal.help = true;
                }
            }
            Cmd::Cancel => self.cancel_or_leave(),
            Cmd::Leave => self.leave_normal(),
        }
    }

    fn await_letter(&mut self, what: Awaiting) {
        if let Some(normal) = self.normal.as_mut() {
            normal.awaiting = Some(what);
        }
    }

    /// Esc lets go of what is going on, and leaves when nothing is.
    fn cancel_or_leave(&mut self) {
        let Some(normal) = self.normal.as_mut() else {
            return;
        };
        if normal.visual.take().is_some() {
            self.session.term.lock().selection = None;
        } else if std::mem::take(&mut normal.highlight) {
            // The matches of a search stop being marked.
        } else {
            self.leave_normal();
        }
    }

    /// `motion`, `n` times, and the screen follows the cursor.
    fn motion(&mut self, motion: ViMotion, n: usize) {
        ops::motion(&mut self.session.term.lock(), motion, n);
    }

    /// The top of the history, or the bottom of the screen.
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
        if self.normal.as_ref().is_some_and(|n| n.visual.is_some()) {
            self.copy(cx);
            self.session.term.lock().selection = None;
            if let Some(normal) = self.normal.as_mut() {
                normal.visual = None;
            }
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
