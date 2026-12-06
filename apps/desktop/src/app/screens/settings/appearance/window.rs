//! How the window itself looks: see-through, blurred, padded.

use gpui::{AnyElement, Context, Pixels, Point, SharedString, Window, div, prelude::*};

use super::super::form::{section, setting_inline};
use crate::{
    app::Silentium,
    i18n::{Msg, t},
    settings::appearance::{OPACITY, PADDING},
    ui::{handler, slider, slider_fraction, stepper, switch},
};

/// The opacity at `fraction` along the slider, in whole percents.
fn opacity_at(fraction: f32) -> f32 {
    let value = OPACITY.0 + fraction * (OPACITY.1 - OPACITY.0);
    (value * 100.).round() / 100.
}

impl Silentium {
    /// The mouse moved with the opacity slider held.
    pub(crate) fn drag_opacity(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let opacity = opacity_at(slider_fraction(
            self.appearance_ui.opacity_track.get(),
            position,
        ));
        self.apply_appearance(window, cx, |a| a.window.opacity = opacity);
    }

    /// The mouse let go of the slider: keep what it came to.
    pub(crate) fn end_opacity_drag(&mut self) {
        if std::mem::take(&mut self.appearance_ui.opacity_drag) {
            self.settings.save();
        }
    }

    pub(super) fn window_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let w = self.settings.appearance.window.clone();
        let fraction = (w.opacity - OPACITY.0) / (OPACITY.1 - OPACITY.0);
        let opacity = div()
            .flex()
            .items_center()
            .gap_3()
            .child(slider(
                fraction,
                self.appearance_ui.opacity_track.clone(),
                |this, fraction, window, cx| {
                    this.appearance_ui.opacity_drag = true;
                    let opacity = opacity_at(fraction);
                    this.apply_appearance(window, cx, |a| a.window.opacity = opacity);
                },
                cx,
            ))
            .child(
                div()
                    .w(gpui::px(40.))
                    .flex()
                    .justify_end()
                    .text_sm()
                    .text_color(gpui::rgb(crate::theme::ui().muted))
                    .child(format!("{:.0}%", w.opacity * 100.)),
            );

        let blur = switch(
            "window-blur",
            w.blur,
            handler(|this, window, cx| {
                this.change_appearance(window, cx, |a| a.window.blur = !a.window.blur)
            }),
            cx,
        );

        let step = |delta: f32| {
            let next = w.padding + delta;
            (next >= PADDING.0 && next <= PADDING.1).then(|| {
                handler(move |this, window, cx| {
                    this.change_appearance(window, cx, |a| a.window.padding = next)
                })
            })
        };
        let padding = stepper(
            "window-padding",
            SharedString::from(format!("{} px", w.padding)),
            step(-2.),
            step(2.),
            cx,
        );

        section(
            t(Msg::Window),
            vec![
                setting_inline(t(Msg::Opacity), t(Msg::OpacityNote), opacity),
                setting_inline(t(Msg::Blur), t(Msg::BlurNote), blur),
                setting_inline(t(Msg::Padding), t(Msg::PaddingBlurb), padding),
            ],
        )
    }
}
