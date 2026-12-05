//! The cursor's blink.

use std::time::Duration;

use gpui::Context;

use crate::terminal::view::TerminalView;

const CURSOR_BLINK: Duration = Duration::from_millis(530);

impl TerminalView {
    /// Starts the blink timer; it stops by itself when the view goes away.
    pub(in crate::terminal) fn start_blinking(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CURSOR_BLINK).await;
                if this.update(cx, |this, cx| this.blink(cx)).is_err() {
                    break; // the view is gone
                }
            }
        })
        .detach();
    }

    /// One tick of the cursor blink. Programs can ask for a steady cursor.
    fn blink(&mut self, cx: &mut Context<Self>) {
        let blinking = self.session.term.lock().cursor_style().blinking;
        let was_on = self.cursor_on;
        self.cursor_on = if !blinking || std::mem::take(&mut self.keep_cursor_on) {
            true
        } else {
            !self.cursor_on
        };
        if self.cursor_on != was_on {
            cx.notify();
        }
    }
}
