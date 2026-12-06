//! The PTY and the terminal emulator.
//!
//! - `session`: the PTY and the `alacritty_terminal` grid it feeds
//! - `process`: which program is in the foreground of the PTY
//! - `shell`: which shell starts, in which directory, and with which terminfo

mod process;
mod session;
mod shell;

pub use session::Session;
pub use shell::program as shell_program;
