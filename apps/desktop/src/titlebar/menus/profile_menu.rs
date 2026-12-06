//! The menu behind the chevron: a new tab (with the default profile) and a
//! way to the profile settings. It opens right under the chevron.

use gpui::{
    Context, Corner, MouseButton, MouseDownEvent, SharedString, anchored, deferred, div, point,
    prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::{
    app::{SettingsPage, Silentium},
    i18n::{Msg, t},
    theme::{BORDER, CARD, HOVER, MUTED, TEXT},
};

/// Space between the title bar and the menu.
const GAP: f32 = 8.;

/// What a row does when clicked.
#[derive(Clone, Copy)]
enum Action {
    NewTab,
    ProfileSettings,
}

impl Silentium {
    /// A transparent cover over the window, so a click anywhere else closes
    /// the menu. The menu itself is drawn by [`Self::profile_menu`], on top.
    pub(crate) fn profile_menu_backdrop(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let close = cx.listener(|this, _: &MouseDownEvent, _, cx| {
            this.menu_open = false;
            cx.notify();
        });
        deferred(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .on_mouse_down(MouseButton::Left, close),
        )
    }

    fn profile_row(
        &self,
        action: Action,
        glyph: Icon,
        label: &'static str,
        hint: Option<&'static str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = SharedString::from(format!("profile-menu-{label}"));
        div()
            .id(id.clone())
            .group(id.clone())
            .h(px(32.))
            .px_2()
            .gap_2()
            .flex()
            .items_center()
            .rounded_md()
            .text_sm()
            .text_color(rgb(TEXT))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(HOVER)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.menu_open = false;
                match action {
                    Action::NewTab => this.add_tab(cx),
                    Action::ProfileSettings => this.open_settings_page(SettingsPage::Profiles, cx),
                }
                cx.notify();
            }))
            .child(
                crate::ui::icon(glyph)
                    .size(px(15.))
                    .group_hover(id, |s| s.text_color(rgb(TEXT))),
            )
            .child(div().flex_1().child(label))
            .children(hint.map(|h| div().text_xs().text_color(rgb(MUTED)).child(h)))
    }

    /// Placed inside the element that holds the chevron. An absolute child
    /// with no inset sits right below its parent's content, which is the
    /// bottom of the chevron button, so only the gap is added.
    pub(crate) fn profile_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        deferred(
            anchored()
                .anchor(Corner::TopLeft)
                .offset(point(px(0.), px(GAP)))
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .id("profile-menu")
                        .w(px(220.))
                        .p_1()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(BORDER))
                        .bg(rgb(CARD))
                        .shadow_lg()
                        // Clicks inside must not reach the backdrop.
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(self.profile_row(
                            Action::NewTab,
                            Icon::Plus,
                            t(Msg::NewTab),
                            Some("⌘T"),
                            cx,
                        ))
                        .child(div().my_1().h(px(1.)).bg(rgb(BORDER)))
                        .child(self.profile_row(
                            Action::ProfileSettings,
                            Icon::Settings,
                            t(Msg::ProfileSettings),
                            None,
                            cx,
                        )),
                ),
        )
        .with_priority(1)
    }
}
