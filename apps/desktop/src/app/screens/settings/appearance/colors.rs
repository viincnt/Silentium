//! Editing the colors of the theme in use, and saving them as a theme.

use gpui::{AnyElement, Context, Entity, SharedString, Window, div, prelude::*, px, rgb};
use lucide_static_svg::Icon;

use super::super::form::{button, note};
use crate::{
    app::{Notice, Silentium},
    i18n::{Msg, t},
    theme::{
        scheme::{ANSI_NAMES, Slot},
        ui,
    },
    ui::{TextField, handler, icon},
};

fn slot_label(slot: Slot) -> &'static str {
    match slot {
        Slot::Background => t(Msg::Background),
        Slot::Foreground => t(Msg::Foreground),
        Slot::Cursor => t(Msg::Cursor),
        Slot::Selection => t(Msg::Selection),
        Slot::Ansi(i) => ANSI_NAMES[i],
    }
}

impl Silentium {
    /// Makes each field say its color, unless it is being typed in.
    fn sync_color_fields(&mut self, window: &Window, cx: &mut Context<Self>) {
        let scheme = self.scheme().clone();
        for (slot, field) in &self.appearance_ui.fields {
            if field.read(cx).focus.is_focused(window) {
                continue;
            }
            let text = scheme.color(*slot).to_string();
            field.update(cx, |f, cx| {
                f.invalid = false;
                f.set_text(&text, cx);
            });
        }
    }

    fn color_cell(&self, slot: Slot) -> AnyElement {
        let color = self.scheme().color(slot).0;
        let field: Option<Entity<TextField>> = self
            .appearance_ui
            .fields
            .iter()
            .find(|(s, _)| *s == slot)
            .map(|(_, f)| f.clone());
        let colors = ui();
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .size(px(22.))
                    .flex_none()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(colors.scrollbar))
                    .bg(rgb(color)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(rgb(colors.muted))
                    .child(slot_label(slot)),
            )
            .children(field)
            .into_any_element()
    }

    /// "Customize colors": a header that unfolds the editor.
    pub(super) fn colors_block(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let colors = ui();
        let open = self.appearance_ui.colors_open;
        let header = div()
            .id("colors-toggle")
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .group("colors-toggle")
            .px_4()
            .py(px(14.))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.appearance_ui.colors_open = !this.appearance_ui.colors_open;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(t(Msg::CustomizeColors)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.muted))
                            .child(t(Msg::CustomizeColorsBlurb)),
                    ),
            )
            .child(
                icon(if open {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                })
                .size(px(16.))
                .group_hover("colors-toggle", |s| s.text_color(rgb(colors.text))),
            );
        div()
            .flex()
            .flex_col()
            .child(header)
            .when(open, |s| s.child(self.colors_editor(window, cx)))
            .into_any_element()
    }

    fn colors_editor(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        self.sync_color_fields(window, cx);
        let colors = ui();

        let main = [
            Slot::Background,
            Slot::Foreground,
            Slot::Cursor,
            Slot::Selection,
        ]
        .map(|slot| self.color_cell(slot));
        let column = |range: std::ops::Range<usize>| {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_2()
                .children(range.map(|i| self.color_cell(Slot::Ansi(i))))
        };
        let palette = div()
            .flex()
            .gap_8()
            .child(column(0..8))
            .child(column(8..16));

        let scheme = self.scheme().clone();
        let modified = self.is_modified(&scheme);
        let mut actions = Vec::new();
        if modified {
            actions.push(button(
                "theme-discard",
                t(Msg::Discard),
                handler(|this, window, cx| this.discard_scheme_edits(window, cx)),
                cx,
            ));
        }
        if self.scheme_is_user_theme() {
            actions.push(button(
                "theme-delete",
                t(Msg::Delete),
                handler(|this, window, cx| this.delete_scheme(window, cx)),
                cx,
            ));
        }

        let notice = self.appearance_ui.notice.map(|n| {
            let text = match n {
                Notice::Saved => t(Msg::Saved),
                Notice::Problem(msg) => t(msg),
            };
            note(text)
        });

        let save = div()
            .flex()
            .items_center()
            .gap_2()
            .child(self.appearance_ui.name.clone())
            .child(button(
                "theme-save",
                t(Msg::Save),
                handler(|this, window, cx| this.save_scheme_as_theme(window, cx)),
                cx,
            ));

        let editing = SharedString::from(format!(
            "{}{}",
            scheme.name,
            if modified {
                format!(" ({})", t(Msg::Modified))
            } else {
                String::new()
            }
        ));

        let label = |text: &'static str| {
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.muted))
                .child(text.to_uppercase())
        };
        let [bg, fg, cursor, selection] = main;
        let main = div()
            .flex()
            .gap_8()
            .child(div().flex_1().flex().flex_col().gap_2().child(bg).child(fg))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(cursor)
                    .child(selection),
            );

        div()
            .px_4()
            .pb_4()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .pt_4()
                    .border_t_1()
                    .border_color(rgb(colors.border))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .child(div().text_sm().child(editing))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.muted))
                                    .child(t(Msg::ColorsBlurb)),
                            ),
                    )
                    .child(div().flex().flex_none().gap_2().children(actions)),
            )
            .child(main)
            .child(label(t(Msg::AnsiColors)))
            .child(palette)
            .child(
                div()
                    .pt_4()
                    .border_t_1()
                    .border_color(rgb(colors.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(div().text_sm().child(t(Msg::SaveTheme)))
                    .child(save),
            )
            .children(notice)
            .into_any_element()
    }
}
