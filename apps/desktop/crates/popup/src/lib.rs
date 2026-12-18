//! How a dropdown comes and goes: it fades in while sliding down a few
//! pixels, and fades out the same way, faster. To be seen leaving, a menu is
//! not removed when it is closed; it stays for [`EXIT`] in the `Closing` state.

use std::time::Duration;

use gpui::{
    Animation, AnimationElement, AnimationExt, Div, IntoElement, SharedString, Stateful, Styled,
    ease_out_quint, px,
};

/// How long a menu takes to appear, and to leave.
const ENTER: Duration = Duration::from_millis(160);
pub const EXIT: Duration = Duration::from_millis(100);
/// How far a menu travels while it fades.
const SLIDE: f32 = 6.;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Popup {
    #[default]
    Closed,
    Open,
    /// Fading out; gone for good once [`EXIT`] has passed.
    Closing,
}

impl Popup {
    /// Whether the menu is on screen at all, even if it is on its way out.
    pub fn is_shown(self) -> bool {
        self != Self::Closed
    }

    /// Whether the menu is open and takes clicks.
    pub fn is_open(self) -> bool {
        self == Self::Open
    }
}

/// Fades `element` in or out, for what has no place of its own to slide from
/// (a dialog over the window).
pub fn fade<E: Styled + IntoElement + 'static>(
    element: E,
    popup: Popup,
    id: &'static str,
) -> AnimationElement<E> {
    let leaving = popup == Popup::Closing;
    let (name, duration) = if leaving {
        ("out", EXIT)
    } else {
        ("in", ENTER)
    };
    element.with_animation(
        SharedString::from(format!("{id}-{name}")),
        Animation::new(duration).with_easing(ease_out_quint()),
        move |element, t| element.opacity(if leaving { 1. - t } else { t }),
    )
}

/// Gives `menu` its entrance or exit. `top` is where it sits when it rests
/// (the menu must be positioned, so `top` has an effect).
pub fn motion(
    menu: Stateful<Div>,
    popup: Popup,
    id: &'static str,
    top: f32,
) -> AnimationElement<Stateful<Div>> {
    let leaving = popup == Popup::Closing;
    let (name, duration) = if leaving {
        ("out", EXIT)
    } else {
        ("in", ENTER)
    };
    menu.with_animation(
        SharedString::from(format!("{id}-{name}")),
        Animation::new(duration).with_easing(ease_out_quint()),
        move |menu, t| {
            // 0 when hidden, 1 when at rest.
            let shown = if leaving { 1. - t } else { t };
            menu.opacity(shown).top(px(top - SLIDE * (1. - shown)))
        },
    )
}
