//! Searching what is on the screen and in its history: `/` forward, `?`
//! backward, `n` and `N` for the next and the one before.

use gpui::Context;

use super::{keys::Press, ops};
use crate::view::TerminalView;

/// What is being typed after `/` or `?`.
pub(crate) struct Prompt {
    pub(crate) forward: bool,
    pub(crate) text: String,
}

impl TerminalView {
    pub(super) fn open_prompt(&mut self, forward: bool) {
        if let Some(normal) = self.normal.as_mut() {
            normal.prompt = Some(Prompt {
                forward,
                text: String::new(),
            });
        }
    }

    pub(super) fn prompt_key(&mut self, press: Press, cx: &mut Context<Self>) {
        let Some(normal) = self.normal.as_mut() else {
            return;
        };
        let Some(prompt) = normal.prompt.as_mut() else {
            return;
        };
        match press {
            Press::Char(c) => prompt.text.push(c),
            Press::Named(name) => match name.as_str() {
                "backspace" => {
                    if prompt.text.pop().is_none() {
                        normal.prompt = None;
                    }
                }
                "escape" => normal.prompt = None,
                "enter" => {
                    let Prompt { forward, text } = normal.prompt.take().unwrap_or(Prompt {
                        forward: true,
                        text: String::new(),
                    });
                    if !text.is_empty() {
                        normal.last_search = Some((text.clone(), forward));
                        self.find(&text, forward, cx);
                    }
                }
                _ => {}
            },
            Press::Ctrl(_) => {}
        }
    }

    /// `n` goes on the way the search went, `N` the other way.
    pub(super) fn search_again(&mut self, reverse: bool, cx: &mut Context<Self>) {
        let Some((text, forward)) = self.normal.as_ref().and_then(|n| n.last_search.clone()) else {
            return;
        };
        self.find(&text, forward != reverse, cx);
    }

    /// Moves the cursor to the next place `text` is, from where it is, and
    /// shows the match selected (unless text is being selected already: then
    /// the selection grows to the match).
    fn find(&mut self, text: &str, forward: bool, _: &mut Context<Self>) {
        let visual = self.normal.as_ref().is_some_and(|n| n.visual.is_some());
        let found = ops::find(&mut self.session.term.lock(), text, forward, !visual);
        if found
            && !visual
            && let Some(normal) = self.normal.as_mut()
        {
            normal.match_selected = true;
        }
    }
}
