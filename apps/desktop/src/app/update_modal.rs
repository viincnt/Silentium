//! The notice of a new release: a dialog over the window with what is new
//! and the choice to install now or later, which also shows the download
//! while it goes on.

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, MouseButton, MouseDownEvent, Window, div,
    prelude::*, px, rgb, rgba,
};

use super::{Silentium, UpdateState, notes_view};
use i18n::{Msg, t};
use popup::{self, Popup};
use theme::ui;

/// The width of the dialog.
const WIDTH: f32 = 460.;
/// The notes scroll when they are taller than this.
const NOTES_MAX_H: f32 = 240.;

impl Silentium {
    pub(crate) fn open_update_modal(&mut self, cx: &mut Context<Self>) {
        self.update_modal = Popup::Open;
        cx.notify();
    }

    /// Takes the dialog away once its exit has played.
    fn close_update_modal(&mut self, cx: &mut Context<Self>) {
        if !self.update_modal.is_open() {
            return;
        }
        self.update_modal = Popup::Closing;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(popup::EXIT).await;
            let _ = this.update(cx, |this, cx| {
                if this.update_modal == Popup::Closing {
                    this.update_modal = Popup::Closed;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// "Later": the dialog goes, and does not come back for this version.
    pub(crate) fn dismiss_update(&mut self, cx: &mut Context<Self>) {
        if let UpdateState::Available(release) = &self.update.state {
            self.settings.updates.dismissed = release.version.to_string();
            self.settings.save();
        }
        self.close_update_modal(cx);
    }

    /// What the keys do while the dialog is open: Enter installs, Escape
    /// sends it away. Returns whether the key was taken.
    pub(crate) fn update_modal_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        if !self.update_modal.is_open() {
            return false;
        }
        let available = matches!(self.update.state, UpdateState::Available(_));
        match key {
            "escape" if available => self.dismiss_update(cx),
            "escape" if !matches!(self.update.state, UpdateState::Installing(_)) => {
                self.close_update_modal(cx)
            }
            "enter" if available => self.install_update(cx),
            _ => {}
        }
        true
    }

    /// The dialog and the veil behind it; they cover the window under the
    /// title bar, which keeps working.
    pub(crate) fn update_modal_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.update_modal.is_shown() {
            return None;
        }
        let colors = ui();
        let (release, installing) = match &self.update.state {
            UpdateState::Available(release) => (release, false),
            UpdateState::Installing(release) => (release, true),
            // Nothing on offer: only a failed install has something to say.
            UpdateState::Failed(_) => return Some(self.failed_view(cx)),
            _ => return None,
        };

        let mut card = div()
            .id("update-card")
            .occlude()
            .w(px(WIDTH))
            .max_w_full()
            .p_5()
            .flex()
            .flex_col()
            .gap_3()
            .rounded_xl()
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.bg))
            .shadow_lg()
            .text_color(rgb(colors.text))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.muted))
                            .child(t(Msg::UpdateNotifyTitle)),
                    )
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("Silentium {}", release.version)),
                    ),
            );

        if !release.notes.trim().is_empty() {
            card = card.child(
                div()
                    .id("update-notes")
                    .max_h(px(NOTES_MAX_H))
                    .overflow_y_scroll()
                    .child(notes_view(&release.notes)),
            );
        }

        card = if installing {
            card.child(
                div()
                    .text_sm()
                    .text_color(rgb(colors.muted))
                    .child(self.installing_text(release)),
            )
        } else {
            card.child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(self.modal_button(
                        "update-later",
                        t(Msg::UpdateLater),
                        false,
                        cx,
                        |t, cx| t.dismiss_update(cx),
                    ))
                    .child(self.modal_button(
                        "update-now",
                        t(Msg::UpdateInstall),
                        true,
                        cx,
                        |t, cx| t.install_update(cx),
                    )),
            )
        };
        Some(self.veil(card.into_any_element(), !installing, cx))
    }

    /// The dialog for an update that did not go through.
    fn failed_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = ui();
        let UpdateState::Failed(why) = &self.update.state else {
            return div().into_any_element();
        };
        let card = div()
            .id("update-card")
            .occlude()
            .w(px(WIDTH))
            .max_w_full()
            .p_5()
            .flex()
            .flex_col()
            .gap_3()
            .rounded_xl()
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.bg))
            .shadow_lg()
            .text_color(rgb(colors.text))
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t(Msg::UpdateFailed)),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(colors.muted))
                    .child(why.clone()),
            )
            .child(div().flex().justify_end().child(self.modal_button(
                "update-close",
                t(Msg::UpdateLater),
                false,
                cx,
                |t, cx| t.close_update_modal(cx),
            )));
        self.veil(card.into_any_element(), true, cx)
    }

    /// Dims the window and centers `card` over it. A press on the veil sends
    /// the dialog away, when it may go.
    fn veil(&self, card: AnyElement, dismissable: bool, cx: &mut Context<Self>) -> AnyElement {
        let veil = div()
            .id("update-veil")
            .absolute()
            .size_full()
            .occlude()
            .bg(rgba(0x0000_0073))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _: &MouseDownEvent, _: &mut Window, cx| {
                    if dismissable {
                        match this.update.state {
                            UpdateState::Available(_) => this.dismiss_update(cx),
                            _ => this.close_update_modal(cx),
                        }
                    }
                }),
            );
        let layer = div()
            .absolute()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .child(veil)
            .child(card);
        popup::fade(layer, self.update_modal, "update-modal").into_any_element()
    }

    fn modal_button(
        &self,
        id: &'static str,
        label: &'static str,
        primary: bool,
        cx: &mut Context<Self>,
        run: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let colors = ui();
        let button = div()
            .id(id)
            .h(px(32.))
            .px_4()
            .flex()
            .items_center()
            .rounded_lg()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| run(this, cx)));
        if primary {
            button
                .bg(rgb(colors.text))
                .text_color(rgb(colors.bg))
                .hover(|s| s.opacity(0.88))
        } else {
            button
                .border_1()
                .border_color(rgb(colors.border))
                .hover(|s| s.bg(rgb(colors.hover)))
        }
        .child(label)
        .into_any_element()
    }
}
