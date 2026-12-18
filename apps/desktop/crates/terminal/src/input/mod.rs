//! How the user drives the terminal.
//!
//! - `keyboard`: key presses, the input method, clipboard and sending to the shell
//! - `mouse`: the mouse and its wheel: reporting to programs, and selection
//! - `normal`: normal mode, vi and Vimium keys to move, search and copy
//! - `focus`: window focus, the hollow cursor and focus reports
//! - `bind`: connects window events to the handlers above

mod bind;
mod focus;
mod keyboard;
mod mouse;
mod normal;

pub(super) use mouse::Link;
pub(super) use normal::Normal;
pub use normal::{
    Cmd, Keymap, NORMAL_COMMANDS, NormalCommand, NormalGroup, normal_token, parse_sequence,
    sequence_caps, sequences_clash,
};
