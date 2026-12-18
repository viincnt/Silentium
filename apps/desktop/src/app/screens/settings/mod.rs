//! The settings screen: a sidebar of pages, and the page picked.
//!
//! - `form`: the sections and rows the pages are made of
//! - `appearance`: theme, colors, font, window, language
//! - `profiles`, `about`

mod about;
mod appearance;
mod form;
mod notes;
mod profiles;
mod shortcuts;
mod updates;

pub(crate) use notes::notes_view;
pub(crate) use profiles::ProfilesUi;
pub(crate) use shortcuts::ShortcutsUi;
pub(crate) use updates::{UpdateState, UpdateUi};

use gpui::{
    Context, FontWeight, IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent, SharedString,
    Window, div, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::app::Silentium;
use i18n::{Msg, t};
use theme::{scheme::mix, ui};
use ui::{close_dropdown, icon};

const SIDEBAR_W: f32 = 220.;
/// The sidebar shows only icons in a window narrower than this.
const COMPACT_BELOW: f32 = 720.;
const SIDEBAR_COMPACT_W: f32 = 60.;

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
        let compact = f32::from(window.viewport_size().width) < COMPACT_BELOW;
        let (sidebar_w, gutter) = if compact {
            (SIDEBAR_COMPACT_W, 16.)
        } else {
            (SIDEBAR_W, 32.)
        };
        let body = match page {
            SettingsPage::Appearance => self.appearance_page(window, cx),
            SettingsPage::Profiles => self.profiles_page(window, cx),
            SettingsPage::Shortcuts => self.shortcuts_page(cx),
            SettingsPage::About => {
                let updates = self.updates_section(cx);
                about::about(updates)
            }
        };

        // Sizes come from the flex layout, not from percentages, so the
        // screen follows the window as it grows and shrinks: the sidebar
        // stretches to the full height, the page takes the width left.
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .child(
                div()
                    .w(px(sidebar_w))
                    .flex_none()
                    .p_3()
                    .gap_1()
                    .flex()
                    .flex_col()
                    .border_r_1()
                    .border_color(rgb(colors.border))
                    .bg(rgb(mix(colors.bg, colors.text, 0.025)))
                    .when(!compact, |s| {
                        s.child(
                            div()
                                .px_2()
                                .pt_2()
                                .pb_4()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(t(Msg::Settings)),
                        )
                    })
                    .children(
                        SettingsPage::ALL
                            .into_iter()
                            .map(|p| self.sidebar_item(p, compact, cx)),
                    ),
            )
            .child(
                div()
                    .id("settings-page")
                    .flex_1()
                    .min_w_0()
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
                            .w_full()
                            .max_w(px(1100.))
                            .mx_auto()
                            .p(px(gutter))
                            .flex()
                            .flex_col()
                            .gap_6()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_4()
                                    .child(
                                        div()
                                            .size(px(44.))
                                            .flex_none()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded_xl()
                                            .bg(rgb(colors.card))
                                            .border_1()
                                            .border_color(rgb(colors.border))
                                            .child(
                                                icon(page.icon())
                                                    .size(px(20.))
                                                    .text_color(rgb(colors.text)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.))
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
                                    ),
                            )
                            .child(body),
                    ),
            )
    }

    fn sidebar_item(
        &self,
        page: SettingsPage,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let selected = self.settings_page == page;
        let colors = ui();
        let id = SharedString::from(format!("settings-nav-{}", page.label()));
        div()
            .id(id.clone())
            .group(id.clone())
            .relative()
            .h(px(38.))
            .px_3()
            .gap_3()
            .flex()
            .items_center()
            .when(compact, |s| s.justify_center())
            .rounded_lg()
            .text_sm()
            .cursor_pointer()
            .text_color(rgb(if selected { colors.text } else { colors.muted }))
            .when(selected, |s| s.bg(rgb(colors.hover)))
            .when(!selected, |s| {
                s.hover(|s| s.bg(rgb(colors.card)).text_color(rgb(colors.text)))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.settings_page = page;
                close_dropdown(|this| &mut this.appearance_ui.dropdown, this, window, cx);
                cx.notify();
            }))
            // The mark of the page in use, on the edge like Windows Terminal's.
            .when(selected, |s| {
                s.child(
                    div()
                        .absolute()
                        .left(px(-4.))
                        .top(px(11.))
                        .w(px(3.))
                        .h(px(16.))
                        .rounded_full()
                        .bg(rgb(colors.ring)),
                )
            })
            .child(
                icon(page.icon())
                    .size(px(16.))
                    .text_color(rgb(if selected { colors.text } else { colors.muted }))
                    .group_hover(id, |s| s.text_color(rgb(colors.text))),
            )
            .when(!compact, |s| s.child(page.label()))
    }
}
