//! Copy and paste.

use alacritty_terminal::{grid::Scroll, term::TermMode};
use gpui::{ClipboardItem, Context};

use crate::view::TerminalView;

impl TerminalView {
    pub(in crate::input) fn copy(&self, cx: &mut Context<Self>) {
        if let Some(text) = self.session.term.lock().selection_to_string() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    pub(in crate::input) fn paste(&mut self, cx: &mut Context<Self>) {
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
