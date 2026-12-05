//! The PTY and the terminal emulator.

mod session;
#[cfg(unix)]
mod terminfo;

pub use session::Session;
