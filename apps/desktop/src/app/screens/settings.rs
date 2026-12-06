//! The settings screen: a sidebar of pages, and the page picked.
//!
//! Nothing here is editable yet. Font, size and colors are constants in
//! `theme`, and the shell comes from `$SHELL`; the pages show what is in use.

use std::{process::Command, sync::OnceLock};

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, SharedString, div, img, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::{
    app::{SITE_URL, Silentium, VERSION},
    assets::APP_ICON,
    i18n::{Msg, t},
    terminal::shell_program,
    theme::{BG, BORDER, CARD, FONT_SIZE, GREEN, HOVER, LINE_H, MONO, MUTED, PAD, SELECTION, TEXT},
    ui::icon,
};

const SIDEBAR_W: f32 = 220.;
/// Width of the label column in a row, so the values line up.
const LABEL_W: f32 = 180.;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum SettingsPage {
    #[default]
    Appearance,
    Profiles,
    About,
}

impl SettingsPage {
    const ALL: [Self; 3] = [Self::Appearance, Self::Profiles, Self::About];

    fn label(self) -> &'static str {
        match self {
            Self::Appearance => t(Msg::Appearance),
            Self::Profiles => t(Msg::Profiles),
            Self::About => t(Msg::About),
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Appearance => Icon::Palette,
            Self::Profiles => Icon::SquareTerminal,
            Self::About => Icon::Info,
        }
    }

    fn blurb(self) -> &'static str {
        match self {
            Self::Appearance => t(Msg::AppearanceBlurb),
            Self::Profiles => t(Msg::ProfilesBlurb),
            Self::About => t(Msg::AboutBlurb),
        }
    }
}

impl Silentium {
    pub(crate) fn settings_screen(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let page = self.settings_page;
        let body = match page {
            SettingsPage::Appearance => appearance(),
            SettingsPage::Profiles => profiles(),
            SettingsPage::About => about(),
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
                    .border_color(rgb(BORDER))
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
                                        div().text_sm().text_color(rgb(MUTED)).child(page.blurb()),
                                    ),
                            )
                            .child(body),
                    ),
            )
    }

    fn sidebar_item(&self, page: SettingsPage, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let selected = self.settings_page == page;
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
            .text_color(rgb(if selected { TEXT } else { MUTED }))
            .when(selected, |s| s.bg(rgb(CARD)))
            .when(!selected, |s| {
                s.hover(|s| s.bg(rgb(HOVER)).text_color(rgb(TEXT)))
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.settings_page = page;
                cx.notify();
            }))
            .child(
                icon(page.icon())
                    .size(px(15.))
                    .text_color(rgb(if selected { TEXT } else { MUTED }))
                    .group_hover(id, |s| s.text_color(rgb(TEXT))),
            )
            .child(page.label())
    }
}

/// A titled block of rows, closed by a rule.
fn section(title: &'static str, rows: Vec<AnyElement>) -> AnyElement {
    div()
        .pt_4()
        .border_t_1()
        .border_color(rgb(BORDER))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .children(rows)
        .into_any_element()
}

/// A label and its value.
fn row(label: &'static str, value: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .text_sm()
        .child(
            div()
                .w(px(LABEL_W))
                .flex_none()
                .text_color(rgb(MUTED))
                .child(label),
        )
        .child(div().flex_1().min_w_0().child(value))
        .into_any_element()
}

fn note(text: &'static str) -> AnyElement {
    div()
        .text_xs()
        .text_color(rgb(MUTED))
        .child(text)
        .into_any_element()
}

fn swatch(hex: u32) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .size(px(16.))
                .rounded_sm()
                .border_1()
                .border_color(rgb(BORDER))
                .bg(rgb(hex)),
        )
        .child(
            div()
                .font_family(MONO)
                .text_color(rgb(MUTED))
                .child(format!("#{hex:06x}")),
        )
}

fn appearance() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(section(
            t(Msg::TerminalFont),
            vec![
                row(t(Msg::Family), MONO),
                row(t(Msg::Size), format!("{FONT_SIZE} px")),
                row(t(Msg::LineHeight), format!("{LINE_H} px")),
                row(t(Msg::Padding), format!("{PAD} px")),
            ],
        ))
        .child(section(
            t(Msg::Colors),
            vec![
                row(t(Msg::Background), swatch(BG)),
                row(t(Msg::Surface), swatch(CARD)),
                row(t(Msg::Text), swatch(TEXT)),
                row(t(Msg::MutedText), swatch(MUTED)),
                row(t(Msg::Accent), swatch(GREEN)),
                row(t(Msg::Selection), swatch(SELECTION)),
            ],
        ))
        .child(note(t(Msg::FixedNote)))
        .into_any_element()
}

fn profiles() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(section(
            t(Msg::DefaultProfile),
            vec![
                row(t(Msg::Shell), shell_program()),
                row(t(Msg::Arguments), t(Msg::LoginShell)),
                row(t(Msg::StartsIn), t(Msg::StartsInValue)),
            ],
        ))
        .child(note(t(Msg::ProfilesNote)))
        .into_any_element()
}

fn link_row(
    id: &'static str,
    title: &'static str,
    detail: &'static str,
    glyph: Icon,
    url: String,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .child(div().text_sm().child(title))
                .child(div().text_xs().text_color(rgb(MUTED)).child(detail)),
        )
        .child(
            div()
                .id(id)
                .h(px(32.))
                .px_3()
                .gap_2()
                .flex()
                .items_center()
                .rounded_md()
                .border_1()
                .border_color(rgb(BORDER))
                .text_sm()
                .cursor_pointer()
                .hover(|s| s.bg(rgb(HOVER)))
                .on_click(move |_, _, cx| cx.open_url(&url))
                .child(icon(glyph).size(px(15.)).text_color(rgb(TEXT)))
                .child(t(Msg::Open)),
        )
        .into_any_element()
}

/// The macOS version, asked once: it is a process spawn.
fn os_name() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        let version = cfg!(target_os = "macos")
            .then(|| Command::new("sw_vers").arg("-productVersion").output().ok())
            .flatten()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty());
        match (std::env::consts::OS, version) {
            ("macos", Some(v)) => format!("macOS {v}"),
            (os, _) => os.to_owned(),
        }
    })
}

fn about() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_6()
        // Identity.
        .child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(img(APP_ICON).size(px(72.)).flex_none().rounded_xl())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Silentium"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(MUTED))
                                .child(t(Msg::Tagline)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(MUTED))
                                .child(format!("{} {VERSION}", t(Msg::Version))),
                        ),
                ),
        )
        .child(section(
            t(Msg::SystemInformation),
            vec![
                row(t(Msg::OperatingSystem), os_name()),
                row(t(Msg::Architecture), std::env::consts::ARCH),
            ],
        ))
        .child(section(
            t(Msg::Links),
            vec![
                link_row(
                    "about-docs",
                    t(Msg::Docs),
                    t(Msg::DocsDetail),
                    Icon::BookOpen,
                    format!("{SITE_URL}/docs"),
                ),
                link_row(
                    "about-changelog",
                    t(Msg::Changelog),
                    t(Msg::ChangelogDetail),
                    Icon::FileText,
                    format!("{SITE_URL}/changelog"),
                ),
            ],
        ))
        .child(
            div()
                .pt_4()
                .border_t_1()
                .border_color(rgb(BORDER))
                .text_xs()
                .text_color(rgb(MUTED))
                .child(t(Msg::Copyright)),
        )
        .into_any_element()
}
