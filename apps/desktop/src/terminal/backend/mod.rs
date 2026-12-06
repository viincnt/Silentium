//! The PTY and the terminal emulator.
//!
//! - `session`: the PTY and the `alacritty_terminal` grid it feeds
//! - `shell`: which shell starts, in which directory, and with which terminfo

mod session;
mod shell;

pub use session::Session;
pub use shell::program as shell_program;
