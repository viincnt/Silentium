//! The font of the terminal: family, size and line height side by side.

use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px, rgb};

use lucide_static_svg::Icon;

use super::{
    super::form::{block, header_action, section_with, setting_inline},
    dropdown_state,
};
use crate::{
    app::{FontList, Silentium},
    i18n::{Msg, t},
    settings::appearance::{FONT_SIZE, Font, LINE_HEIGHT},
    theme::{look, ui},
    ui::{Dropdown, dropdown, handler, pick_handler, stepper},
};

impl Silentium {
    pub(super) fn font_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let font = self.settings.appearance.font.clone();
        let shown = self.appearance_ui.dropdown.is_shown("font");
        let fonts = if shown {
            self.system_fonts(cx)
        } else {
            FontList::default()
        };
        let selected = fonts
            .names
            .iter()
            .position(|f| f.as_ref() == font.family.as_str());
        let sections = vec![
            (SharedString::from(t(Msg::Monospace)), 0..fonts.mono),
            (
                SharedString::from(t(Msg::OtherFonts)),
                fonts.mono..fonts.names.len(),
            ),
        ];
        let names = fonts.names.clone();
        let family = dropdown(
            Dropdown {
                id: "font",
                label: SharedString::from(font.family.clone()),
                options: fonts.names,
                sections,
                selected,
                width: 240.,
                font_preview: true,
            },
            dropdown_state,
            &self.appearance_ui.dropdown,
            pick_handler(move |this, ix, window, cx| {
                if let Some(family) = names.get(ix) {
                    let family = family.to_string();
                    this.change_appearance(window, cx, |a| a.font.family = family);
                }
            }),
            cx,
        );

        let step = |value: f32, delta: f32, range: (f32, f32)| {
            let next = ((value + delta) * 10.).round() / 10.;
            (next >= range.0 - 1e-3 && next <= range.1 + 1e-3).then_some(next)
        };
        let size = stepper(
            "font-size",
            SharedString::from(format!("{} px", font.size)),
            step(font.size, -1., FONT_SIZE).map(|v| {
                handler(move |this, window, cx| {
                    this.change_appearance(window, cx, |a| a.font.size = v)
                })
            }),
            step(font.size, 1., FONT_SIZE).map(|v| {
                handler(move |this, window, cx| {
                    this.change_appearance(window, cx, |a| a.font.size = v)
                })
            }),
            cx,
        );
        let lines = stepper(
            "font-line-height",
            SharedString::from(format!("{:.1}", font.line_height)),
            step(font.line_height, -0.1, LINE_HEIGHT).map(|v| {
                handler(move |this, window, cx| {
                    this.change_appearance(window, cx, |a| a.font.line_height = v)
                })
            }),
            step(font.line_height, 0.1, LINE_HEIGHT).map(|v| {
                handler(move |this, window, cx| {
                    this.change_appearance(window, cx, |a| a.font.line_height = v)
                })
            }),
            cx,
        );

        let reset = header_action(
            "font-reset",
            Icon::RotateCcw,
            t(Msg::Reset),
            handler(|this, window, cx| {
                this.change_appearance(window, cx, |a| a.font = Font::default())
            }),
            cx,
        );

        section_with(
            t(Msg::Text),
            Some(reset),
            vec![
                block(preview()),
                setting_inline(t(Msg::Font), t(Msg::FontBlurb), family),
                setting_inline(t(Msg::Size), "", size),
                setting_inline(t(Msg::LineHeight), "", lines),
            ],
        )
    }
}

/// A few lines of a terminal, in the font and colors in use.
fn preview() -> Div {
    let look = look();
    let colors = ui();
    let c = |i: usize| rgb(look.ansi[i]);
    let line = || div().flex().whitespace_nowrap().overflow_hidden();
    let word = |color, text: &'static str| div().text_color(color).child(text);
    div()
        .px_4()
        .py_3()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded_lg()
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(look.background))
        .text_color(rgb(look.foreground))
        .font_family(look.font_family.clone())
        .text_size(px(look.font_size))
        .line_height(px(look.line_h))
        .child(
            line()
                .child(word(c(4), "~/silentium "))
                .child(word(c(5), "main "))
                .child(word(c(2), "❯ "))
                .child("cargo build --release"),
        )
        .child(
            line()
                .child(word(c(2), "   Compiling "))
                .child("silentium v0.7.0"),
        )
        .child(
            line()
                .child(word(c(2), "    Finished "))
                .child(word(rgb(colors.muted), "release [optimized] in 4.2s")),
        )
        .child(line().child("The quick brown fox → jumps over 0123456789"))
        .child(
            line().child(word(c(3), "!= => -> <= >= === ::")).child(
                div()
                    .ml_1()
                    .w(px(look.font_size * 0.6))
                    .bg(rgb(look.cursor))
                    .child(" "),
            ),
        )
}
