//! How the user drives the terminal.
//!
//! - `keys`: a key press as the bytes a program expects
//! - `keyboard`: key handling and the clipboard
//! - `ime`: the input method (dead keys, accents, CJK)
//! - `mouse`: selection and the wheel

mod ime;
mod keyboard;
mod keys;
mod mouse;
