//! Key handling: the app-level shortcuts, and everything else as bytes for the shell.
//!
//! - `keys`: a key press as the bytes a program expects
//! - `ime`: the input method (dead keys, accents, CJK)
//! - `clipboard`: copy and paste
//! - `send`: sending what was typed to the shell

mod clipboard;
mod ime;
pub(super) mod keys;
mod send;

use alacritty_terminal::term::TermMode;
use gpui::{Context, KeyDownEvent};

use crate::terminal::view::TerminalView;
use keys::key_bytes;

impl TerminalView {
    pub(in crate::terminal) fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        if k.modifiers.platform {
            match k.key.as_str() {
                "c" => self.copy(cx),
                "v" => self.paste(cx),
                _ => {}
            }
            return;
        }

        let app_cursor = self
            .session
            .term
            .lock()
            .mode()
            .contains(TermMode::APP_CURSOR);
        if let Some(bytes) = key_bytes(k, app_cursor) {
            self.send_input(bytes, cx);
            // We handled the key: do not also feed it to the input method,
            // or the text would reach the shell twice.
            cx.stop_propagation();
        }
    }
}
