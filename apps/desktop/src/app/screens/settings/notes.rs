//! The notes of a release, which GitHub holds as Markdown, drawn as text:
//! headings, bullets and paragraphs, without the marks of the Markdown.

use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

use theme::ui;

/// How many blocks are shown; the release page has the rest.
const MAX_BLOCKS: usize = 14;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Block {
    Heading(String),
    Bullet(String),
    Paragraph(String),
}

/// The blocks of some Markdown. A bullet or a paragraph that the source
/// wraps over several lines is one block.
pub(super) fn blocks(markdown: &str) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    // Whether the last block can take one more line of its own.
    let mut open = false;
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            open = false;
            continue;
        }
        let heading = trimmed.trim_start_matches('#');
        if heading.len() < trimmed.len() && heading.starts_with(' ') {
            out.push(Block::Heading(plain(heading)));
            open = false;
        } else if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            out.push(Block::Bullet(plain(item)));
            open = true;
        } else if open {
            if let Some(Block::Bullet(text) | Block::Paragraph(text)) = out.last_mut() {
                text.push(' ');
                text.push_str(&plain(trimmed));
            }
        } else {
            out.push(Block::Paragraph(plain(trimmed)));
            open = true;
        }
    }
    out
}

/// A line without the marks of Markdown: `code`, **bold**, *italic* and the
/// address of a link, which leaves its text.
pub(super) fn plain(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut chars = line.trim().chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '`' | '*' => {}
            '[' => {
                // [text](address): keep the text.
                let mut label = String::new();
                let mut closed = false;
                for next in chars.by_ref() {
                    if next == ']' {
                        closed = true;
                        break;
                    }
                    label.push(next);
                }
                if closed && chars.peek() == Some(&'(') {
                    for next in chars.by_ref() {
                        if next == ')' {
                            break;
                        }
                    }
                    text.push_str(&plain(&label));
                } else {
                    text.push('[');
                    text.push_str(&label);
                    if closed {
                        text.push(']');
                    }
                }
            }
            c => text.push(c),
        }
    }
    text
}

/// The notes as elements.
pub(super) fn notes_view(markdown: &str) -> Div {
    let colors = ui();
    let all = blocks(markdown);
    let more = all.len() > MAX_BLOCKS;
    let mut view = div().flex().flex_col().gap_1();
    for block in all.into_iter().take(MAX_BLOCKS) {
        view = view.child(match block {
            Block::Heading(text) => div()
                .mt_2()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text))
                .child(text),
            Block::Bullet(text) => div()
                .flex()
                .gap_2()
                .text_xs()
                .text_color(rgb(colors.muted))
                .child(div().w(px(8.)).flex_none().child("\u{2022}"))
                .child(div().flex_1().min_w(px(0.)).child(text)),
            Block::Paragraph(text) => div().text_xs().text_color(rgb(colors.muted)).child(text),
        });
    }
    if more {
        view = view.child(
            div()
                .text_xs()
                .text_color(rgb(colors.muted))
                .child("\u{2026}"),
        );
    }
    view
}

#[cfg(test)]
mod tests;
