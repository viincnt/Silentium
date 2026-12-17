//! The About page: what this is, and what it runs on.

use std::{process::Command, sync::OnceLock};

use gpui::{AnyElement, FontWeight, div, img, prelude::*, px, rgb};
use lucide_static_svg::Icon;

use super::form::{note, row, section, setting_icon};
use crate::app::{SITE_URL, VERSION};
use assets::APP_ICON;
use i18n::{Msg, t};
use theme::ui;
use ui::icon;

fn open_button(id: &'static str, url: String) -> AnyElement {
    div()
        .id(id)
        .h(px(30.))
        .px_3()
        .gap_2()
        .flex()
        .items_center()
        .rounded_lg()
        .border_1()
        .border_color(rgb(ui().border))
        .bg(rgb(ui().bg))
        .text_sm()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(ui().hover)))
        .on_click(move |_, _, cx| cx.open_url(&url))
        .child(
            icon(Icon::ExternalLink)
                .size(px(14.))
                .text_color(rgb(ui().text)),
        )
        .child(t(Msg::Open))
        .into_any_element()
}

fn link_row(
    id: &'static str,
    title: &'static str,
    detail: &'static str,
    glyph: Icon,
    url: String,
) -> AnyElement {
    setting_icon(glyph, title, detail, open_button(id, url))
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

pub fn about(updates: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_6()
        // Identity.
        .child(
            div()
                .p_5()
                .flex()
                .items_center()
                .gap_5()
                .rounded_xl()
                .border_1()
                .border_color(rgb(ui().border))
                .bg(rgb(ui().card))
                .child(img(APP_ICON).size(px(80.)).flex_none().rounded_xl())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xl()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Silentium"),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(rgb(ui().muted))
                                        .child(format!("{} {VERSION}", t(Msg::Version))),
                                ),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(ui().muted))
                                .child(t(Msg::Tagline)),
                        ),
                ),
        )
        .child(updates)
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
        .child(section(
            t(Msg::Credits),
            std::iter::once(note(t(Msg::CreditsBlurb)))
                .chain(theme::classic::CREDITS.iter().map(|c| {
                    link_row(
                        c.project,
                        c.project,
                        c.author,
                        Icon::Palette,
                        c.url.to_owned(),
                    )
                }))
                .collect(),
        ))
        .child(
            div()
                .pt_4()
                .border_t_1()
                .border_color(rgb(ui().border))
                .text_xs()
                .text_color(rgb(ui().muted))
                .child(t(Msg::Copyright)),
        )
        .into_any_element()
}
