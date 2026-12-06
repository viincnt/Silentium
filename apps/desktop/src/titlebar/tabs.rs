//! The tab strip. Tabs shrink down to `TAB_MIN_W`; past that the strip
//! scrolls horizontally, and the active tab is kept in view.

use gpui::{
    AnyElement, Context, Div, DragMoveEvent, MouseButton, MouseDownEvent, Render, ScrollWheelEvent,
    SharedString, Stateful, Window, div, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::{
    app::{Content, Silentium, Tab},
    theme::{TAB_H, TAB_MAX_W, TAB_MIN_W, ui},
    ui::icon_button,
};

/// What leads a tab: a green dot for a shell, an icon for a screen.
pub(super) fn marker(tab: &Tab) -> AnyElement {
    match tab.content {
        Content::Terminal(_) => div()
            .flex_none()
            .size(px(8.))
            .rounded_full()
            .bg(rgb(ui().accent))
            .into_any_element(),
        Content::Settings => crate::ui::icon(Icon::Settings)
            .size(px(14.))
            .flex_none()
            .into_any_element(),
    }
}

/// What is carried while a tab is dragged. The tab is named by its own id,
/// since its place in the strip changes as it is dragged.
#[derive(Clone)]
struct DraggedTab {
    id: usize,
    title: SharedString,
    terminal: bool,
}

/// The tab lifted off the strip, following the mouse. Meanwhile the strip
/// shows a faded tab where it would land, and the others make room for it.
impl Render for DraggedTab {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .h(px(TAB_H))
            .w(px(GHOST_W))
            .px_3()
            .gap_2()
            .flex()
            .items_center()
            .rounded_lg()
            .border_1()
            .border_color(rgb(ui().border))
            .bg(rgb(ui().card))
            .shadow_lg()
            .text_sm()
            .text_color(rgb(ui().text))
            .when(self.terminal, |d| {
                d.child(
                    div()
                        .flex_none()
                        .size(px(8.))
                        .rounded_full()
                        .bg(rgb(ui().accent)),
                )
            })
            .child(div().min_w(px(0.)).truncate().child(self.title.clone()))
    }
}

/// How wide the tab that follows the mouse is.
const GHOST_W: f32 = 160.;

impl Silentium {
    fn tab(&self, ix: usize, tab: &Tab, cx: &mut Context<Self>) -> Stateful<Div> {
        let active = ix == self.active;
        let id = tab.id;
        let dragging = self.dragging_tab == Some(id);
        div()
            .id(("tab", id))
            .h(px(TAB_H))
            .w(px(TAB_MAX_W))
            .min_w(px(TAB_MIN_W))
            .flex_shrink()
            .px_3()
            .gap_2()
            .flex()
            .items_center()
            .rounded_t_lg()
            .text_sm()
            .cursor_pointer()
            // The tab being dragged is lifted off, leaving a faded one in its place.
            .when(dragging, |d| d.opacity(0.35))
            .when(active, |d| d.bg(rgb(ui().card)).text_color(rgb(ui().text)))
            .when(!active, |d| {
                d.text_color(rgb(ui().muted))
                    .hover(|s| s.bg(rgb(ui().card)).text_color(rgb(ui().text)))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                    // The tab is not a place to move the window from.
                    cx.stop_propagation();
                    this.select_tab(ix, cx)
                }),
            )
            .on_drag(
                DraggedTab {
                    id,
                    title: tab.title.clone(),
                    terminal: tab.terminal().is_some(),
                },
                |dragged, _, _, cx| cx.new(|_| dragged.clone()),
            )
            // Trade places with the dragged tab once the mouse is past the
            // middle of this one.
            .on_drag_move(
                cx.listener(move |this, ev: &DragMoveEvent<DraggedTab>, _, cx| {
                    let dragged = ev.drag(cx).id;
                    this.dragging_tab = Some(dragged);
                    let (Some(from), Some(to)) = (this.tab_ix(dragged), this.tab_ix(id)) else {
                        return;
                    };
                    let x = ev.event.position.x;
                    let past_middle = if from < to {
                        x > ev.bounds.center().x
                    } else {
                        x < ev.bounds.center().x
                    };
                    if from != to && ev.bounds.contains(&ev.event.position) && past_middle {
                        this.move_tab(from, to, cx);
                    }
                }),
            )
            .child(marker(tab))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .child(tab.title.clone()),
            )
            .child(
                icon_button(format!("tab-close-{ix}"), Icon::X, 22., 14.)
                    // Keep the click from also selecting the tab being closed.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| this.close_tab(ix, cx))),
            )
    }

    pub(super) fn tab_strip(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("tab-strip")
            .flex()
            .flex_shrink()
            .min_w(px(0.))
            .gap_1()
            .overflow_x_scroll()
            .track_scroll(&self.tab_scroll)
            // A plain mouse wheel only scrolls vertically; let it scroll the strip.
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let delta = ev.delta.pixel_delta(px(TAB_H));
                if delta.y.abs() > delta.x.abs() {
                    let mut offset = this.tab_scroll.offset();
                    let min = -this.tab_scroll.max_offset().width;
                    offset.x = (offset.x + delta.y).clamp(min, px(0.));
                    this.tab_scroll.set_offset(offset);
                    cx.notify();
                }
            }))
            .children(
                self.tabs
                    .iter()
                    .enumerate()
                    .map(|(ix, tab)| self.tab(ix, tab, cx)),
            )
    }
}
