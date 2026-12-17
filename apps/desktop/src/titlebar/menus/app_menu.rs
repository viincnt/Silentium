//! The dropdown behind the button at the right of the title bar.

use gpui::{
    Context, MouseButton, MouseDownEvent, SharedString, deferred, div, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::app::{Menu, SITE_URL, SettingsPage, Silentium, VERSION};
use i18n::{Msg, t};
use popup::motion;
use theme::{TITLEBAR_H, ui};

/// What an entry does when clicked.
#[derive(Clone, Copy)]
enum Action {
    Settings,
    Docs,
    Update,
}

impl Silentium {
    fn app_menu_row(
        &self,
        action: Action,
        icon: Icon,
        label: &'static str,
        // The hint, and whether it is news (an update is waiting).
        hint: Option<(String, bool)>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = SharedString::from(format!("app-menu-{label}"));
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
            .text_color(rgb(ui().text))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(ui().hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.close_menu(Menu::App, cx);
                match action {
                    Action::Settings => this.open_settings(cx),
                    Action::Docs => cx.open_url(&format!("{SITE_URL}/docs")),
                    Action::Update => {
                        this.open_settings_page(SettingsPage::About, cx);
                        // One already found is shown as it is.
                        if this.update_on_offer().is_none() {
                            this.check_for_updates(true, cx);
                        }
                    }
                }
                cx.notify();
            }))
            .child(
                ui::icon(icon)
                    .size(px(15.))
                    .group_hover(id, |s| s.text_color(rgb(ui().text))),
            )
            .child(div().flex_1().child(label))
            .children(hint.map(|(h, news)| {
                div()
                    .text_xs()
                    .text_color(rgb(if news { ui().accent } else { ui().muted }))
                    .child(h)
            }))
    }

    /// A transparent backdrop covers the window so a click anywhere else closes it.
    pub(crate) fn app_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let close = cx.listener(|this, _: &MouseDownEvent, _, cx| {
            this.close_menu(Menu::App, cx);
        });

        deferred(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                // A menu on its way out no longer takes clicks.
                .when(self.app_menu.is_open(), |d| {
                    d.on_mouse_down(MouseButton::Left, close)
                })
                .child(motion(
                    div()
                        .id("app-menu-list")
                        .absolute()
                        .top(px(TITLEBAR_H))
                        .right(px(12.))
                        .w(px(200.))
                        .p_1()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(ui().border))
                        .bg(rgb(ui().card))
                        .shadow_lg()
                        // Clicks inside must not reach the backdrop.
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(self.app_menu_row(
                            Action::Settings,
                            Icon::Settings,
                            t(Msg::Settings),
                            None,
                            cx,
                        ))
                        .child(self.app_menu_row(
                            Action::Docs,
                            Icon::BookOpen,
                            t(Msg::Docs),
                            None,
                            cx,
                        ))
                        .child(self.app_menu_row(
                            Action::Update,
                            Icon::CircleArrowUp,
                            t(Msg::Update),
                            Some(match self.update_on_offer() {
                                Some(version) => (format!("{version} \u{2191}"), true),
                                None => (VERSION.to_owned(), false),
                            }),
                            cx,
                        )),
                    self.app_menu,
                    "app-menu",
                    TITLEBAR_H,
                )),
        )
    }
}
