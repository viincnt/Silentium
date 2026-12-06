//! The About page: what this is, and what it runs on.

use std::{process::Command, sync::OnceLock};

use gpui::{AnyElement, FontWeight, div, img, prelude::*, px, rgb};
use lucide_static_svg::Icon;

use super::form::{row, section};
use crate::{
    app::{SITE_URL, VERSION},
    assets::APP_ICON,
    i18n::{Msg, t},
    theme::ui,
    ui::icon,
};

fn link_row(
    id: &'static str,
    title: &'static str,
    detail: &'static str,
    glyph: Icon,
    url: String,
) -> AnyElement {
    div()
        .px_4()
        .py_3()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(title))
                .child(div().text_xs().text_color(rgb(ui().muted)).child(detail)),
        )
        .child(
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
                .child(icon(glyph).size(px(15.)).text_color(rgb(ui().text)))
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

pub fn about() -> AnyElement {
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
                                .text_color(rgb(ui().muted))
                                .child(t(Msg::Tagline)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(ui().muted))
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
                .border_color(rgb(ui().border))
                .text_xs()
                .text_color(rgb(ui().muted))
                .child(t(Msg::Copyright)),
        )
        .into_any_element()
}
