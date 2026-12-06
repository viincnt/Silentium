//! The input method: dead keys, accents and CJK composition.
//!
//! Plain text never goes through `keys.rs`; the system delivers it here, once
//! composed (`´` then `a` arrives as `á`).

use std::ops::Range;

use gpui::{
    Bounds, Context, ElementInputHandler, EntityInputHandler, Pixels, UTF16Selection, Window,
    canvas, prelude::*, px,
};

use crate::terminal::view::TerminalView;
use crate::theme::look;

impl TerminalView {
    /// An invisible element whose paint registers this view as the window's
    /// input handler while it has focus.
    pub(in crate::terminal) fn input_method(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let focus = self.focus.clone();
        let view = cx.entity();
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, view), cx);
            },
        )
        .absolute()
        .size_full()
    }
}

impl EntityInputHandler for TerminalView {
    fn text_for_range(
        &mut self,
        _range: Range<usize>,
        _adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        None
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: 0..0,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked
            .as_ref()
            .map(|text| 0..text.encode_utf16().count())
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        cx.notify();
    }

    /// Committed text from the input method (`é` after a dead key, for example).
    fn replace_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked = None;
        self.send_input(text.as_bytes().to_vec(), cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked = (!new_text.is_empty()).then(|| new_text.to_owned());
        cx.notify();
    }

    /// Where the input method should anchor its candidate window: the cursor cell.
    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let look = look();
        let term = self.session.term.lock();
        let cursor = term.renderable_content().cursor.point;
        let line = cursor.line.0 + term.grid().display_offset() as i32;
        let origin = element_bounds.origin
            + gpui::point(
                px(look.pad) + self.cell_w * cursor.column.0 as f32,
                px(look.pad + look.line_h * line as f32),
            );
        Some(Bounds::new(
            origin,
            gpui::size(self.cell_w, px(look.line_h)),
        ))
    }

    fn character_index_for_point(
        &mut self,
        _point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}
