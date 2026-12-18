//! What the terminal looks like.
//!
//! - `colors`: the ANSI palette and how terminal colors resolve
//! - `cursor`: the cursor blink
//! - `grid`: the custom element that paints the cells
//! - `scrollbar`: the draggable scrollbar

mod colors;
mod cursor;
mod grid;
mod scrollbar;

pub(crate) use grid::Badge;
