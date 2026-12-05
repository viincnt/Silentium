//! Sending what the user typed to the shell.

use alacritty_terminal::grid::Scroll;
use gpui::Context;

use crate::terminal::view::TerminalView;

impl TerminalView {
    /// Sends user input to the shell, jumping back to the live screen.
    pub(in crate::terminal) fn send_input(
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
}
