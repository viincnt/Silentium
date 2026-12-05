//! Window and keyboard focus: the hollow cursor while unfocused, and focus
//! reports (mode 1004) for programs that ask for them.

use alacritty_terminal::term::TermMode;
use gpui::{Context, Window};

use crate::terminal::view::TerminalView;

impl TerminalView {
    /// Follows the window and keyboard focus.
    fn sync_focus(&mut self, window: &Window, cx: &mut Context<Self>) {
        let focused = window.is_window_active() && self.focus.is_focused(window);
        if focused != self.focused {
            self.focused = focused;
            cx.notify();
        }
        if focused != self.reported_focus {
            self.reported_focus = focused;
            let wanted = self
                .session
                .term
                .lock()
                .mode()
                .contains(TermMode::FOCUS_IN_OUT);
            if wanted {
                self.session.write(if focused {
                    &b"\x1b[I"[..]
                } else {
                    &b"\x1b[O"[..]
                });
            }
        }
    }

    /// Registers the focus and window-activation observers, once. Needs a
    /// window, so it runs on the first render.
    pub(in crate::terminal) fn observe_focus_once(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if std::mem::replace(&mut self.observing, true) {
            return;
        }
        let focus = self.focus.clone();
        cx.on_focus_in(&focus, window, |this, window, cx| {
            this.sync_focus(window, cx)
        })
        .detach();
        cx.on_focus_out(&focus, window, |this, _, window, cx| {
            this.sync_focus(window, cx)
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| this.sync_focus(window, cx))
            .detach();
        self.sync_focus(window, cx);
    }
}
