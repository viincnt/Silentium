//! Following links by keyboard: `f` puts a short name on every address on
//! screen, and typing the name opens it. `F` and `yf` copy it instead.

use gpui::Context;

use super::keys::{Press, labels};
use crate::{display::Badge, view::TerminalView};

pub(crate) struct Hints {
    items: Vec<Hint>,
    /// What has been typed of a name.
    typed: String,
    /// Copy the address instead of opening it.
    copy: bool,
}

struct Hint {
    label: String,
    url: String,
    row: usize,
    col: usize,
}

impl Hints {
    pub(crate) fn copies(&self) -> bool {
        self.copy
    }

    pub(crate) fn typed(&self) -> &str {
        &self.typed
    }
}

impl TerminalView {
    pub(super) fn start_hints(&mut self, copy: bool) {
        let links = self.visible_links();
        if links.is_empty() {
            return;
        }
        let items = labels(links.len())
            .into_iter()
            .zip(links)
            .map(|(label, (url, row, col))| Hint {
                label,
                url,
                row,
                col,
            })
            .collect();
        if let Some(normal) = self.normal.as_mut() {
            normal.hints = Some(Hints {
                items,
                typed: String::new(),
                copy,
            });
        }
    }

    pub(super) fn hint_key(&mut self, press: Press, cx: &mut Context<Self>) {
        let Some(hints) = self.normal.as_mut().and_then(|n| n.hints.as_mut()) else {
            return;
        };
        match press {
            Press::Named(name) if name == "escape" => {
                if let Some(normal) = self.normal.as_mut() {
                    normal.hints = None;
                }
            }
            Press::Named(name) if name == "backspace" => {
                hints.typed.pop();
            }
            Press::Char(c) => {
                hints.typed.push(c.to_ascii_lowercase());
                let typed = hints.typed.clone();
                if !hints.items.iter().any(|h| h.label.starts_with(&typed)) {
                    // Nothing is named that way: the key is ignored.
                    hints.typed.pop();
                    return;
                }
                let Some(hint) = hints.items.iter().find(|h| h.label == typed) else {
                    return;
                };
                let (url, copy) = (hint.url.clone(), hints.copy);
                if let Some(normal) = self.normal.as_mut() {
                    normal.hints = None;
                }
                if copy {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(url));
                } else {
                    cx.open_url(&url);
                }
            }
            _ => {}
        }
    }

    /// The names to draw over the links, with what of each is typed already.
    pub(crate) fn hint_badges(&self) -> Vec<Badge> {
        let Some(hints) = self.normal.as_ref().and_then(|n| n.hints.as_ref()) else {
            return Vec::new();
        };
        hints
            .items
            .iter()
            .filter(|h| h.label.starts_with(&hints.typed))
            .map(|h| Badge {
                row: h.row,
                col: h.col,
                text: h.label.to_uppercase(),
                typed: hints.typed.chars().count(),
            })
            .collect()
    }
}
