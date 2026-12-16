//! What the user chose about the terminal itself, in every tab.

use serde::{Deserialize, Serialize};

/// The lengths of history the settings screen steps through.
pub const SCROLLBACK_STEPS: [usize; 8] = [0, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000, 100_000];

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Terminal {
    /// Lines kept above the screen to scroll back to. Each costs memory for
    /// every column of the window, written to or not, so the default stays
    /// well under what a tab would ever need to keep.
    pub scrollback: usize,
}

impl Default for Terminal {
    fn default() -> Self {
        Self { scrollback: 5_000 }
    }
}

impl Terminal {
    /// Brings every value inside what the app allows, for a file edited by hand.
    pub fn clamp(&mut self) {
        self.scrollback = self
            .scrollback
            .min(SCROLLBACK_STEPS[SCROLLBACK_STEPS.len() - 1]);
    }

    /// The step below the scrollback in use, when there is one.
    pub fn less_scrollback(&self) -> Option<usize> {
        SCROLLBACK_STEPS
            .iter()
            .rev()
            .copied()
            .find(|&n| n < self.scrollback)
    }

    /// The step above the scrollback in use, when there is one.
    pub fn more_scrollback(&self) -> Option<usize> {
        SCROLLBACK_STEPS
            .iter()
            .copied()
            .find(|&n| n > self.scrollback)
    }
}

#[cfg(test)]
mod tests;
