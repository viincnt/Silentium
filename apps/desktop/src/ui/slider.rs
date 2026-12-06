//! A slider: a track with a knob, from 0 to 1. A press sets the value where
//! it landed; moving with the button down is handled by whoever owns the
//! drag, with [`slider_fraction`].

use std::{cell::Cell, rc::Rc};

use gpui::{
    Bounds, Context, IntoElement, MouseButton, MouseDownEvent, Pixels, Point, canvas, div,
    prelude::*, px, relative, rgb,
};

use crate::{app::Silentium, theme::ui};

const TRACK_W: f32 = 220.;
const KNOB: f32 = 16.;

/// Where `x` falls along `track`, from 0 to 1.
pub fn slider_fraction(track: Bounds<Pixels>, position: Point<Pixels>) -> f32 {
    let width = f32::from(track.size.width);
    if width <= 0. {
        return 0.;
    }
    ((f32::from(position.x) - f32::from(track.origin.x)) / width).clamp(0., 1.)
}

/// `track` receives the bounds of the slider each time it is drawn.
/// `press` is told the fraction a press landed on.
pub fn slider<F>(
    fraction: f32,
    track: Rc<Cell<Bounds<Pixels>>>,
    press: F,
    cx: &mut Context<Silentium>,
) -> impl IntoElement + use<F>
where
    F: Fn(&mut Silentium, f32, &mut gpui::Window, &mut Context<Silentium>) + 'static,
{
    let colors = ui();
    let bounds = track.clone();
    let knob_x = fraction.clamp(0., 1.) * (TRACK_W - KNOB);
    div()
        .relative()
        .w(px(TRACK_W))
        .h(px(20.))
        .flex()
        .items_center()
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                press(this, slider_fraction(bounds.get(), ev.position), window, cx)
            }),
        )
        .child(
            canvas(move |b, _, _| track.set(b), |_, _, _, _| {})
                .absolute()
                .size_full(),
        )
        .child(
            div()
                .w_full()
                .h(px(4.))
                .rounded_full()
                .bg(rgb(colors.hover))
                .child(
                    div()
                        .h_full()
                        .rounded_full()
                        .w(relative(fraction.clamp(0., 1.)))
                        .bg(rgb(colors.ring)),
                ),
        )
        .child(
            div()
                .absolute()
                .left(px(knob_x))
                .size(px(KNOB))
                .rounded_full()
                .border_1()
                .border_color(rgb(colors.border))
                .bg(gpui::white())
                .shadow_sm(),
        )
}
