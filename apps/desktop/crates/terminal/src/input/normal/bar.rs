//! What normal mode says about itself: its name, what is half typed, the
//! search being typed. A small label in the corner of the terminal.

use alacritty_terminal::selection::SelectionType;
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

use crate::view::TerminalView;
use theme::ui;

impl TerminalView {
    /// The label for the corner, when normal mode is on.
    pub(crate) fn normal_bar(&self) -> Option<Div> {
        let normal = self.normal.as_ref()?;
        let colors = ui();
        let name = match normal.visual {
            Some(SelectionType::Lines) => "VISUAL LINE",
            Some(SelectionType::Block) => "VISUAL BLOCK",
            Some(_) => "VISUAL",
            None => "NORMAL",
        };
        let detail = if let Some(prompt) = &normal.prompt {
            format!(
                "{}{}\u{258f}",
                if prompt.forward { '/' } else { '?' },
                prompt.text
            )
        } else if let Some(hints) = &normal.hints {
            let what = if hints.copies() {
                "copy link"
            } else {
                "open link"
            };
            format!("{what} {}", hints.typed().to_uppercase())
        } else {
            let count = normal.count.map(|n| n.to_string()).unwrap_or_default();
            let pending = normal.pending.map(String::from).unwrap_or_default();
            format!("{count}{pending}")
        };
        Some(
            div()
                .absolute()
                .bottom(px(10.))
                .right(px(16.))
                .h(px(24.))
                .px_2()
                .gap_2()
                .flex()
                .items_center()
                .rounded_md()
                .border_1()
                .border_color(rgb(colors.border))
                .bg(rgb(colors.card))
                .text_xs()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.accent))
                        .child(name),
                )
                .when(!detail.is_empty(), |bar| {
                    bar.child(div().text_color(rgb(colors.text)).child(detail))
                }),
        )
    }
}
