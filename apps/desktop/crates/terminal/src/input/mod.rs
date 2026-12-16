//! How the user drives the terminal.
//!
//! - `keyboard`: key presses, the input method, clipboard and sending to the shell
//! - `mouse`: the mouse and its wheel: reporting to programs, and selection
//! - `focus`: window focus, the hollow cursor and focus reports
//! - `bind`: connects window events to the handlers above

mod bind;
mod focus;
mod keyboard;
mod mouse;

pub(super) use mouse::Link;
