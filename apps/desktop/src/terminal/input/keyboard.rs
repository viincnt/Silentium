//! Key handling and the clipboard.

use alacritty_terminal::{grid::Scroll, term::TermMode};
use gpui::{ClipboardItem, Context, KeyDownEvent};

use super::keys::key_bytes;
use crate::terminal::view::TerminalView;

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

    /// Sends user input to the shell, jumping back to the live screen.
    pub(super) fn send_input(
        &mut self,
        bytes: impl Into<std::borrow::Cow<'static, [u8]>>,
        cx: &mut Context<Self>,
    ) {
        {
            let mut term = self.session.term.lock();
            term.selection = None;
            term.scroll_display(Scroll::Bottom);
        }
        self.session.write(bytes);
        self.cursor_on = true;
        self.keep_cursor_on = true;
        cx.notify();
    }

    fn copy(&self, cx: &mut Context<Self>) {
        if let Some(text) = self.session.term.lock().selection_to_string() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let bracketed = self
            .session
            .term
            .lock()
            .mode()
            .contains(TermMode::BRACKETED_PASTE);
        let bytes = if bracketed {
            format!("\x1b[200~{text}\x1b[201~").into_bytes()
        } else {
            text.replace("\r\n", "\r").replace('\n', "\r").into_bytes()
        };
        self.session.term.lock().scroll_display(Scroll::Bottom);
        self.session.write(bytes);
    }
}
