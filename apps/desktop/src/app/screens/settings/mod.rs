//! The settings screen: a sidebar of pages, and the page picked.
//!
//! - `form`: the sections and rows the pages are made of
//! - `appearance`: theme, colors, font, window, language
//! - `profiles`, `about`

mod about;
mod appearance;
mod form;
mod profiles;
mod shortcuts;

pub(crate) use profiles::ProfilesUi;
pub(crate) use shortcuts::ShortcutsUi;

use gpui::{
    Context, FontWeight, IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent, SharedString,
    Window, div, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::app::Silentium;
use i18n::{Msg, t};
use theme::ui;
use ui::{close_dropdown, icon};

const SIDEBAR_W: f32 = 220.;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum SettingsPage {
    #[default]
    Appearance,
    Profiles,
    Shortcuts,
    About,
}

impl SettingsPage {
    const ALL: [Self; 4] = [
        Self::Appearance,
        Self::Profiles,
        Self::Shortcuts,
        Self::About,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Appearance => t(Msg::Appearance),
            Self::Profiles => t(Msg::Profiles),
            Self::Shortcuts => t(Msg::Shortcuts),
            Self::About => t(Msg::About),
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Appearance => Icon::Palette,
            Self::Profiles => Icon::SquareTerminal,
            Self::Shortcuts => Icon::Keyboard,
            Self::About => Icon::Info,
        }
    }

    fn blurb(self) -> &'static str {
        match self {
            Self::Appearance => t(Msg::AppearanceBlurb),
            Self::Profiles => t(Msg::ProfilesBlurb),
            Self::Shortcuts => t(Msg::ShortcutsBlurb),
            Self::About => t(Msg::AboutBlurb),
        }
    }
}

impl Silentium {
    pub(crate) fn settings_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let page = self.settings_page;
        let colors = ui();
        let body = match page {
            SettingsPage::Appearance => self.appearance_page(window, cx),
            SettingsPage::Profiles => self.profiles_page(window, cx),
            SettingsPage::Shortcuts => self.shortcuts_page(cx),
            SettingsPage::About => about::about(),
        };

        div()
            .size_full()
            .flex()
            .child(
                div()
                    .w(px(SIDEBAR_W))
                    .flex_none()
                    .h_full()
                    .p_3()
                    .gap_1()
                    .flex()
                    .flex_col()
                    .border_r_1()
                    .border_color(rgb(colors.border))
                    .child(
                        div()
                            .px_2()
                            .pt_2()
                            .pb_3()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t(Msg::Settings)),
                    )
                    .children(
                        SettingsPage::ALL
                            .into_iter()
                            .map(|p| self.sidebar_item(p, cx)),
                    ),
            )
            .child(
                div()
                    .id("settings-page")
                    .flex_1()
                    .h_full()
                    .overflow_y_scroll()
                    // A drag that started on a slider goes on over the whole page.
                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| {
                        if this.appearance_ui.opacity_drag {
                            if ev.pressed_button == Some(MouseButton::Left) {
                                this.drag_opacity(ev.position, window, cx);
                            } else {
                                this.end_opacity_drag();
                            }
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _: &MouseUpEvent, _, _| this.end_opacity_drag()),
                    )
                    .child(
                        div()
                            .max_w(px(720.))
                            .p(px(32.))
                            .flex()
                            .flex_col()
                            .gap_6()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_2xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(page.label()),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(rgb(colors.muted))
                                            .child(page.blurb()),
                                    ),
                            )
                            .child(body),
                    ),
            )
    }

    fn sidebar_item(&self, page: SettingsPage, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let selected = self.settings_page == page;
        let colors = ui();
        let id = SharedString::from(format!("settings-nav-{}", page.label()));
        div()
            .id(id.clone())
            .group(id.clone())
            .h(px(34.))
            .px_2()
            .gap_2()
            .flex()
            .items_center()
            .rounded_md()
            .text_sm()
            .cursor_pointer()
            .text_color(rgb(if selected { colors.text } else { colors.muted }))
            .when(selected, |s| s.bg(rgb(colors.card)))
            .when(!selected, |s| {
                s.hover(|s| s.bg(rgb(colors.hover)).text_color(rgb(colors.text)))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.settings_page = page;
                close_dropdown(|this| &mut this.appearance_ui.dropdown, this, window, cx);
                cx.notify();
            }))
            .child(
                icon(page.icon())
                    .size(px(15.))
                    .text_color(rgb(if selected { colors.text } else { colors.muted }))
                    .group_hover(id, |s| s.text_color(rgb(colors.text))),
            )
            .child(page.label())
    }
}
