//! The frame counter: how many frames the window drew in the last second and
//! what each took to prepare, for finding out why something feels slow. It
//! counts frames, so it reads 0 when nothing moves.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use gpui::{Context, Div, FontWeight, div, prelude::*, px, rgb};

use super::Silentium;
use theme::ui;

/// How often the numbers are redrawn while it is on.
const REFRESH: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(crate) struct Hud {
    pub(crate) on: bool,
    /// When each frame of the last second began.
    frames: VecDeque<Instant>,
    /// The frame drawn only to refresh the numbers is not one to count.
    refreshing: bool,
    /// What building the window's views took, last frame and the worst of the
    /// last second.
    ui: Duration,
    worst: Duration,
    /// The longest wait between two frames in the last second.
    gap: Duration,
}

impl Hud {
    /// Called by every frame, with how long its views took to build.
    pub(crate) fn frame(&mut self, started: Instant, took: Duration) {
        if !self.on {
            return;
        }
        if std::mem::take(&mut self.refreshing) {
            return;
        }
        while self
            .frames
            .front()
            .is_some_and(|t| started.duration_since(*t) > Duration::from_secs(1))
        {
            self.frames.pop_front();
        }
        self.gap = match self.frames.back() {
            Some(last) => self.gap.max(started.duration_since(*last)),
            None => Duration::ZERO,
        };
        if self.frames.len() < 2 {
            self.gap = Duration::ZERO;
        }
        self.frames.push_back(started);
        self.ui = took;
        self.worst = self.worst.max(took);
    }

    fn fps(&self) -> usize {
        self.frames.len()
    }
}

impl Silentium {
    pub(crate) fn toggle_hud(&mut self, cx: &mut Context<Self>) {
        self.hud.on = !self.hud.on;
        self.hud = Hud {
            on: self.hud.on,
            ..Hud::default()
        };
        cx.notify();
        if !self.hud.on {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH).await;
                let alive = this.update(cx, |this, cx| {
                    if !this.hud.on {
                        return false;
                    }
                    // Forget the frames that are more than a second old, so a
                    // still window reads 0 and not what it last drew.
                    let now = Instant::now();
                    while this
                        .hud
                        .frames
                        .front()
                        .is_some_and(|t| now.duration_since(*t) > Duration::from_secs(1))
                    {
                        this.hud.frames.pop_front();
                    }
                    if this.hud.frames.is_empty() {
                        this.hud.worst = Duration::ZERO;
                        this.hud.gap = Duration::ZERO;
                    }
                    this.hud.refreshing = true;
                    cx.notify();
                    true
                });
                if !matches!(alive, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// The counter, in the corner of the window.
    pub(crate) fn hud_view(&self, grid: Duration) -> Option<Div> {
        if !self.hud.on {
            return None;
        }
        let colors = ui();
        let ms = |d: Duration| format!("{:.1}", d.as_secs_f32() * 1000.);
        let line = |name: &'static str, value: String| {
            div()
                .flex()
                .justify_between()
                .gap_4()
                .child(div().text_color(rgb(colors.muted)).child(name))
                .child(div().text_color(rgb(colors.text)).child(value))
        };
        Some(
            div()
                .absolute()
                .top(px(8.))
                .right(px(16.))
                .w(px(190.))
                .p_2()
                .flex()
                .flex_col()
                .gap_0p5()
                .rounded_md()
                .border_1()
                .border_color(rgb(colors.border))
                .bg(rgb(colors.card))
                .text_xs()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.accent))
                        .child("Frames"),
                )
                .child(line("frames/s", self.hud.fps().to_string()))
                .child(line("views", format!("{} ms", ms(self.hud.ui))))
                .child(line("views, worst", format!("{} ms", ms(self.hud.worst))))
                .child(line("terminal grid", format!("{} ms", ms(grid))))
                .child(line("longest wait", format!("{} ms", ms(self.hud.gap)))),
        )
    }
}
