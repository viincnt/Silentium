//! How the user drives the terminal.
//!
//! - `keys`: a key press as the bytes a program expects
//! - `keyboard`: key handling and the clipboard
//! - `ime`: the input method (dead keys, accents, CJK)
//! - `mouse`: selection, the wheel, and reporting to programs
//! - `report`: the bytes of a mouse report

mod ime;
mod keyboard;
mod keys;
mod mouse;
mod report;
