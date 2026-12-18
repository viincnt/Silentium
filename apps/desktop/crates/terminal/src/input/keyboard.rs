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

use crate::view::TerminalView;
use keys::key_bytes;

impl TerminalView {
    pub(crate) fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        // Normal mode takes every key, but the ones of the app (Cmd).
        // Copy and paste: Cmd+C and Cmd+V on macOS; Ctrl+Shift+C and Ctrl+Shift+V
        // elsewhere, where Ctrl+C is the interrupt.
        let accelerator = if cfg!(target_os = "macos") {
            k.modifiers.platform
        } else {
            k.modifiers.control && k.modifiers.shift
        };
        if self.normal.is_some() && !accelerator && !k.modifiers.platform {
            self.normal_key(k, cx);
            cx.stop_propagation();
            return;
        }
        if accelerator || k.modifiers.platform {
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
