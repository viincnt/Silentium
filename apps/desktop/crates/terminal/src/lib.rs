//! A terminal: the PTY/emulator backend, how the user's input reaches it, how
//! it is drawn, and the GPUI view that ties them together.
//!
//! - `backend`: the PTY, `$SHELL` and the emulator (no UI code)
//! - `input`: keyboard, clipboard, mouse and the input method
//! - `display`: the grid and the scrollbar
//! - `view`: the view's state and element tree

mod backend;
mod display;
mod input;
mod view;

pub use backend::Launch;
pub use input::{
    Cmd, Keymap, NORMAL_COMMANDS, NormalCommand, NormalGroup, normal_token, parse_sequence,
    sequence_caps, sequences_clash,
};
pub use view::{TerminalEvent, TerminalView};
