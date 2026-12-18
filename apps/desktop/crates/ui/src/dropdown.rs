//! A dropdown: a button showing the choice, and a list under it that fades
//! and slides in and out like the menus of the title bar.
//!
//! Which one is open lives in a [`DropdownState`] the view keeps. A press
//! anywhere outside the list closes it, and that same press on the button
//! must not open it again: `closed_by_press` remembers it for the rest of
//! the press.
//!
//! A long list has a search field at the top. While it is open, Up and Down
//! move through what matches, Enter picks, and Escape closes.

use std::ops::Range;

use gpui::{
    Context, Corner, Entity, FocusHandle, IntoElement, KeyDownEvent, MouseButton, ScrollHandle,
    SharedString, Window, anchored, deferred, div, point, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use super::{PickHandler, TextField, icon};
use popup::{EXIT, Popup, motion};
use theme::ui;

/// Lists longer than this get a search field.
const SEARCH_FROM: usize = 8;
const ROW_H: f32 = 30.;
/// Where the list rests, under the button.
const LIST_TOP: f32 = 36.;

pub struct DropdownState {
    open: Option<&'static str>,
    /// The one fading out, if any.
    closing: Option<&'static str>,
    closed_by_press: bool,
    /// The row Up, Down and Enter act on, among those that match.
    highlight: usize,
    /// The search field, shared: only one list is open at a time.
    pub search: Entity<TextField>,
    /// Where focus returns when a list with a search field closes.
    restore_focus: FocusHandle,
    scroll: ScrollHandle,
}

impl DropdownState {
    pub fn new(search: Entity<TextField>, restore_focus: FocusHandle) -> Self {
        Self {
            open: None,
            closing: None,
            closed_by_press: false,
            highlight: 0,
            search,
            restore_focus,
            scroll: ScrollHandle::new(),
        }
    }

    pub fn is_open(&self, id: &str) -> bool {
        self.open == Some(id)
    }

    /// Open, or on its way out.
    pub fn is_shown(&self, id: &str) -> bool {
        self.is_open(id) || self.closing == Some(id)
    }

    /// The search text changed: start again from the first match.
    pub fn search_changed(&mut self) {
        self.highlight = 0;
        self.scroll.scroll_to_item(0);
    }
}

/// Closes the open list of `state`, letting it fade out.
pub fn close_dropdown<V: 'static>(
    state: fn(&mut V) -> &mut DropdownState,
    this: &mut V,
    window: &mut Window,
    cx: &mut Context<V>,
) {
    let dropdowns = state(this);
    let Some(id) = dropdowns.open.take() else {
        return;
    };
    dropdowns.closing = Some(id);
    if dropdowns.search.read(cx).focus.is_focused(window) {
        window.focus(&dropdowns.restore_focus);
    }
    cx.notify();
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(EXIT).await;
        let _ = this.update(cx, |this, cx| {
            let dropdowns = state(this);
            if dropdowns.closing == Some(id) {
                dropdowns.closing = None;
                cx.notify();
            }
        });
    })
    .detach();
}

#[allow(clippy::too_many_arguments)]
fn open_dropdown<V: 'static>(
    state: fn(&mut V) -> &mut DropdownState,
    id: &'static str,
    selected: Option<usize>,
    selected_row: usize,
    searchable: bool,
    this: &mut V,
    window: &mut Window,
    cx: &mut Context<V>,
) {
    let dropdowns = state(this);
    dropdowns.open = Some(id);
    if dropdowns.closing == Some(id) {
        dropdowns.closing = None;
    }
    dropdowns.highlight = selected.unwrap_or(0);
    // Show the choice in use.
    dropdowns.scroll.scroll_to_item(selected_row);
    if searchable {
        let search = dropdowns.search.clone();
        search.update(cx, |f, cx| f.set_text("", cx));
        window.focus(&search.read(cx).focus);
    }
    cx.notify();
}

/// What a dropdown shows.
pub struct Dropdown {
    pub id: &'static str,
    /// The text on the button.
    pub label: SharedString,
    pub options: Vec<SharedString>,
    /// Headers over runs of options, by index. Empty for none.
    pub sections: Vec<(SharedString, Range<usize>)>,
    /// The option in use.
    pub selected: Option<usize>,
    /// The width of the button and of the list.
    pub width: f32,
    /// Draw each option in the font it names.
    pub font_preview: bool,
}

/// `state` finds the dropdown state in the view, `dropdowns` is that state
/// as it is now.
pub fn dropdown<V: 'static>(
    d: Dropdown,
    state: fn(&mut V) -> &mut DropdownState,
    dropdowns: &DropdownState,
    pick: PickHandler<V>,
    cx: &mut Context<V>,
) -> impl IntoElement + use<V> {
    let colors = ui();
    let Dropdown {
        id,
        label,
        options,
        sections,
        selected,
        width,
        font_preview,
    } = d;
    let open = dropdowns.is_open(id);
    let shown = dropdowns.is_shown(id);
    let searchable = options.len() > SEARCH_FROM;
    // The row of the choice in use, counting the headers over it.
    let selected_row = selected.map_or(0, |sel| {
        sel + sections
            .iter()
            .filter(|(title, r)| !title.is_empty() && !r.is_empty() && r.start <= sel)
            .count()
    });

    let list = shown.then(|| {
        let query = if searchable {
            dropdowns.search.read(cx).text().trim().to_lowercase()
        } else {
            String::new()
        };
        let sections = if sections.is_empty() {
            vec![(SharedString::default(), 0..options.len())]
        } else {
            sections
        };
        // What matches, by index into `options`, in the order shown.
        let mut matches = Vec::new();
        // Where each match sits among the rows (headers are rows too).
        let mut places = Vec::new();
        let mut rows = Vec::new();
        for (title, range) in sections {
            let hits: Vec<usize> = range
                .filter(|&ix| query.is_empty() || options[ix].to_lowercase().contains(&query))
                .collect();
            if hits.is_empty() {
                continue;
            }
            if !title.is_empty() {
                rows.push(
                    div()
                        .h(px(26.))
                        .px_2()
                        .pt_1()
                        .flex()
                        .flex_none()
                        .items_center()
                        .text_xs()
                        .text_color(rgb(colors.muted))
                        .child(title)
                        .into_any_element(),
                );
            }
            for ix in hits {
                let pick = pick.clone();
                let on = selected == Some(ix);
                let lit = open && matches.len() == dropdowns.highlight;
                matches.push(ix);
                places.push(rows.len());
                let option = options[ix].clone();
                rows.push(
                    div()
                        .id(SharedString::from(format!("{id}-{ix}")))
                        .h(px(ROW_H))
                        .px_2()
                        .gap_2()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_between()
                        .rounded(px(6.))
                        .text_sm()
                        .cursor_pointer()
                        .text_color(rgb(if on || lit { colors.text } else { colors.muted }))
                        .when(lit, |s| s.bg(rgb(colors.hover)))
                        .hover(|s| s.bg(rgb(colors.hover)).text_color(rgb(colors.text)))
                        .when(open, |s| {
                            s.on_click(cx.listener(move |this, _, window, cx| {
                                close_dropdown(state, this, window, cx);
                                pick(this, ix, window, cx);
                            }))
                        })
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .when(font_preview, |s| s.font_family(option.clone()))
                                .child(option),
                        )
                        .when(on, |s| {
                            s.child(icon(Icon::Check).size(px(13.)).text_color(rgb(colors.text)))
                        })
                        .into_any_element(),
                );
            }
        }
        let empty = rows.is_empty();
        let count = matches.len();

        let keys = {
            let pick = pick.clone();
            cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                let dropdowns = state(this);
                match ev.keystroke.key.as_str() {
                    "escape" => close_dropdown(state, this, window, cx),
                    "enter" => {
                        if let Some(&ix) = matches.get(dropdowns.highlight) {
                            close_dropdown(state, this, window, cx);
                            pick(this, ix, window, cx);
                        }
                    }
                    "up" | "down" if count > 0 => {
                        let last = count - 1;
                        dropdowns.highlight = match ev.keystroke.key.as_str() {
                            "up" => dropdowns.highlight.saturating_sub(1),
                            _ => (dropdowns.highlight + 1).min(last),
                        };
                        let item = places[dropdowns.highlight];
                        dropdowns.scroll.scroll_to_item(item);
                        cx.notify();
                    }
                    _ => return,
                }
                cx.stop_propagation();
            })
        };

        let panel = div()
            .id(SharedString::from(format!("{id}-list")))
            .occlude()
            .relative()
            .w(px(width))
            .flex()
            .flex_col()
            .rounded_lg()
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.bg))
            .shadow_lg()
            .when(open, |s| {
                s.capture_key_down(keys).on_mouse_down_out(cx.listener(
                    move |this, _, window: &mut Window, cx| {
                        close_dropdown(state, this, window, cx);
                        state(this).closed_by_press = true;
                        // The press that closed it is over once the event is.
                        cx.defer_in(window, move |this, _, _| {
                            state(this).closed_by_press = false
                        });
                    },
                ))
            })
            .when(searchable, |s| {
                s.child(
                    div()
                        .h(px(36.))
                        .px_3()
                        .border_b_1()
                        .border_color(rgb(colors.border))
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            icon(Icon::Search)
                                .size(px(13.))
                                .text_color(rgb(colors.muted)),
                        )
                        .child(div().flex_1().min_w_0().child(dropdowns.search.clone())),
                )
            })
            .child(
                div()
                    .id(SharedString::from(format!("{id}-rows")))
                    .track_scroll(&dropdowns.scroll)
                    .max_h(px(280.))
                    .overflow_y_scroll()
                    .p(px(4.))
                    .flex()
                    .flex_col()
                    .children(rows)
                    .when(empty, |s| {
                        s.child(
                            div()
                                .h(px(ROW_H))
                                .px_2()
                                .flex()
                                .items_center()
                                .text_sm()
                                .text_color(rgb(colors.muted))
                                .child("—"),
                        )
                    }),
            );
        let popup = if open { Popup::Open } else { Popup::Closing };
        // Anchored under the button, and kept inside the window: near the
        // bottom edge it moves up instead of running off the screen.
        deferred(
            anchored()
                .anchor(Corner::TopLeft)
                .offset(point(px(0.), px(LIST_TOP)))
                .snap_to_window_with_margin(px(8.))
                .child(motion(panel, popup, id, 0.)),
        )
        .with_priority(1)
    });

    div()
        .relative()
        .w(px(width))
        .child(
            div()
                .id(SharedString::from(format!("{id}-button")))
                .h(px(30.))
                .pl_3()
                .pr_2()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .rounded_lg()
                .border_1()
                .border_color(rgb(if open { colors.ring } else { colors.border }))
                .bg(rgb(colors.bg))
                .text_sm()
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window: &mut Window, cx| {
                        let dropdowns = state(this);
                        if dropdowns.closed_by_press {
                            dropdowns.closed_by_press = false;
                        } else if dropdowns.is_open(id) {
                            close_dropdown(state, this, window, cx);
                        } else {
                            open_dropdown(
                                state,
                                id,
                                selected,
                                selected_row,
                                searchable,
                                this,
                                window,
                                cx,
                            );
                        }
                    }),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .when(font_preview, |s| s.font_family(label.clone()))
                        .child(label),
                )
                .child(icon(Icon::ChevronsUpDown).size(px(14.))),
        )
        .children(list)
}
