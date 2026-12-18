//! The list of keys, put on screen with `<f1>` or `g?`, with the keys in use
//! (the defaults, or what the user changed).

use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

use super::commands::{NORMAL_COMMANDS, NormalGroup};
use crate::view::TerminalView;
use theme::ui;

impl TerminalView {
    /// The list, when it was asked for.
    pub(crate) fn help_view(&self) -> Option<Div> {
        if !self.normal.as_ref().is_some_and(|n| n.help) {
            return None;
        }
        let colors = ui();
        let mut columns = div().flex().flex_wrap().gap_x_8().gap_y_4();
        for group in NormalGroup::ALL {
            let mut rows = div().flex().flex_col().gap_1().w(px(250.)).child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(colors.accent))
                    .child(group.title()),
            );
            for command in NORMAL_COMMANDS.iter().filter(|c| c.group == group) {
                let keys = self.keymap.sequences_of(command.cmd).join("  ");
                rows = rows.child(
                    div()
                        .flex()
                        .justify_between()
                        .gap_3()
                        .text_xs()
                        .child(
                            div()
                                .min_w(px(0.))
                                .text_color(rgb(colors.muted))
                                .child(command.label),
                        )
                        .child(div().flex_none().text_color(rgb(colors.text)).child(keys)),
                );
            }
            columns = columns.child(rows);
        }
        Some(
            div()
                .absolute()
                .size_full()
                .top_0()
                .left_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .id("normal-help")
                        .occlude()
                        .max_w_full()
                        .max_h_full()
                        .overflow_y_scroll()
                        .p_5()
                        .rounded_xl()
                        .border_1()
                        .border_color(rgb(colors.border))
                        .bg(rgb(colors.bg))
                        .shadow_lg()
                        .child(
                            div()
                                .mb_3()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text))
                                .child("Normal mode keys (any key closes this)"),
                        )
                        .child(columns),
                ),
        )
    }
}
