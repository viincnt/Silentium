//! A terminal: the PTY/emulator backend (`session`) and its GPUI view (`view`).

mod keys;
mod session;
mod view;

pub use view::TerminalView;
