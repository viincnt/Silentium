//! The pieces the settings pages are made of: a titled panel of rows, each
//! row a setting with its control at the right or under it.

use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, IntoElement, div, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use crate::app::Silentium;
use theme::ui;
use ui::{self, icon};

/// The widgets of [`ui`], bound to the root view.
pub type Handler = ui::Handler<Silentium>;
pub type PickHandler = ui::PickHandler<Silentium>;

pub fn handler(
    f: impl Fn(&mut Silentium, &mut gpui::Window, &mut Context<Silentium>) + 'static,
) -> Handler {
    ui::handler(f)
}

pub fn pick_handler(
    f: impl Fn(&mut Silentium, usize, &mut gpui::Window, &mut Context<Silentium>) + 'static,
) -> PickHandler {
    ui::pick_handler(f)
}

/// Space around the content of a row.
const ROW_PAD_X: f32 = 16.;
const ROW_PAD_Y: f32 = 14.;

/// A titled panel: a small header over a rounded card of rows, with a hairline
/// between each row.
pub fn section(title: &'static str, rows: Vec<AnyElement>) -> AnyElement {
    section_with(title, None, rows)
}

/// A [`section`] with something at the right of its header (a reset button).
pub fn section_with(
    title: &'static str,
    action: Option<AnyElement>,
    rows: Vec<AnyElement>,
) -> AnyElement {
    let colors = ui();
    let rows = rows.into_iter().enumerate().map(|(ix, row)| {
        div()
            .w_full()
            .flex()
            .flex_col()
            .when(ix > 0, |s| s.border_t_1().border_color(rgb(colors.border)))
            .child(row)
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .h(px(24.))
                .px_1()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .children(action),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .rounded_xl()
                .border_1()
                .border_color(rgb(colors.border))
                .bg(rgb(colors.card))
                .children(rows),
        )
        .into_any_element()
}

/// A titled list of cards: each of the `cards` is a rounded panel of its
/// own, with a gap between them. A card clips nothing, so what it holds
/// that draws a background (a hover) must round its own corners.
pub fn cards(
    title: &'static str,
    action: Option<AnyElement>,
    cards: Vec<AnyElement>,
) -> AnyElement {
    let colors = ui();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .h(px(24.))
                .px_1()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .children(action),
        )
        .children(cards.into_iter().map(|card| {
            div()
                .flex()
                .flex_col()
                .rounded_xl()
                .border_1()
                .border_color(rgb(colors.border))
                .bg(rgb(colors.card))
                .child(card)
        }))
        .into_any_element()
}

fn heading(title: &'static str, blurb: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(title))
        .when(!blurb.is_empty(), |s| {
            s.child(
                div()
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(rgb(ui().muted))
                    .child(blurb),
            )
        })
}

fn padded() -> Div {
    div().px(px(ROW_PAD_X)).py(px(ROW_PAD_Y))
}

/// A setting whose control needs the width of the panel: its name and what it
/// does, with the control under them.
pub fn setting(title: &'static str, blurb: &'static str, control: impl IntoElement) -> AnyElement {
    padded()
        .flex()
        .flex_col()
        .gap_3()
        .child(heading(title, blurb))
        .child(control)
        .into_any_element()
}

/// A small rounded tile with an icon, to lead a row.
pub fn icon_tile(glyph: Icon) -> Div {
    let colors = ui();
    div()
        .size(px(34.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .bg(rgb(colors.bg))
        .border_1()
        .border_color(rgb(colors.border))
        .child(icon(glyph).size(px(16.)).text_color(rgb(colors.text)))
}

/// A [`setting_inline`] led by an icon.
pub fn setting_icon(
    glyph: Icon,
    title: &'static str,
    blurb: &'static str,
    control: impl IntoElement,
) -> AnyElement {
    padded()
        .min_h(px(64.))
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap_3()
                .child(icon_tile(glyph))
                .child(heading(title, blurb).flex_1().min_w_0()),
        )
        .child(div().flex_none().flex().items_center().child(control))
        .into_any_element()
}

/// A setting with its control at the right.
pub fn setting_inline(
    title: &'static str,
    blurb: &'static str,
    control: impl IntoElement,
) -> AnyElement {
    padded()
        .min_h(px(60.))
        .flex()
        .items_center()
        .justify_between()
        .gap_6()
        .child(heading(title, blurb).flex_1().min_w_0())
        .child(div().flex_none().flex().items_center().child(control))
        .into_any_element()
}

/// Something shown whole in a row of its own, like a preview.
pub fn block(content: impl IntoElement) -> AnyElement {
    padded().flex().flex_col().child(content).into_any_element()
}

/// A label and its value, as plain text.
pub fn row(label: &'static str, value: impl IntoElement) -> AnyElement {
    padded()
        .py(px(12.))
        .flex()
        .items_center()
        .justify_between()
        .gap_6()
        .text_sm()
        .child(div().flex_none().child(label))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_color(rgb(ui().muted))
                .child(value),
        )
        .into_any_element()
}

/// Small print under a section.
pub fn note(text: impl IntoElement) -> AnyElement {
    div()
        .px_1()
        .text_xs()
        .text_color(rgb(ui().muted))
        .child(text)
        .into_any_element()
}

/// A bordered button with a text label.
pub fn button(
    id: impl Into<ElementId>,
    label: &'static str,
    handler: Handler,
    cx: &mut Context<Silentium>,
) -> AnyElement {
    button_with(id, None, label, handler, cx)
}

/// A bordered button with an icon before its label.
pub fn button_with(
    id: impl Into<ElementId>,
    glyph: Option<Icon>,
    label: &'static str,
    handler: Handler,
    cx: &mut Context<Silentium>,
) -> AnyElement {
    let colors = ui();
    div()
        .id(id)
        .h(px(30.))
        .px_3()
        .gap_2()
        .flex()
        .flex_none()
        .items_center()
        .rounded_lg()
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.bg))
        .text_sm()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.hover)))
        .on_click(cx.listener(move |this, _, window, cx| handler(this, window, cx)))
        .children(glyph.map(|g| icon(g).size(px(14.)).text_color(rgb(colors.text))))
        .child(label)
        .into_any_element()
}

/// A quiet button for a section header: an icon and a word, no border.
pub fn header_action(
    id: impl Into<ElementId>,
    glyph: Icon,
    label: &'static str,
    handler: Handler,
    cx: &mut Context<Silentium>,
) -> AnyElement {
    let colors = ui();
    let id: ElementId = id.into();
    let group = gpui::SharedString::from(format!("{id}"));
    div()
        .id(id)
        .group(group.clone())
        .h(px(22.))
        .px_2()
        .gap_1()
        .flex()
        .items_center()
        .rounded_md()
        .text_xs()
        .text_color(rgb(colors.muted))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.hover)).text_color(rgb(colors.text)))
        .on_click(cx.listener(move |this, _, window, cx| handler(this, window, cx)))
        .child(
            icon(glyph)
                .size(px(12.))
                .group_hover(group, |s| s.text_color(rgb(colors.text))),
        )
        .child(label)
        .into_any_element()
}
