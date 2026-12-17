//! The Shortcuts page: every shortcut with its keys. Click one, press the
//! new keys, and it is changed (and saved); Esc cancels.
//!
//! While the page waits for keys, the key bindings are taken away: a press
//! must reach the page, not run the action it is bound to.

use gpui::{
    AnyElement, Context, FocusHandle, FontWeight, KeyDownEvent, SharedString, Subscription, Window,
    div, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;

use super::form::{button_with, handler, note, section};
use crate::{
    app::Silentium,
    shortcuts::{self, ALL, Group, Shortcut},
};
use i18n::{Msg, t};
use theme::ui;
use ui::{icon_button, keycaps};

pub(crate) struct ShortcutsUi {
    /// The shortcut waiting for its new keys.
    recording: Option<&'static str>,
    /// Takes the key presses while one is recorded.
    focus: FocusHandle,
    /// Why the last keys were not taken.
    problem: Option<Msg>,
    _blur: Subscription,
}

impl ShortcutsUi {
    pub fn new(window: &mut Window, cx: &mut Context<Silentium>) -> Self {
        let focus = cx.focus_handle();
        // Going elsewhere ends the wait, and brings the keys back.
        let blur = cx.on_blur(&focus, window, |this, _, cx| this.stop_recording(cx));
        Self {
            recording: None,
            focus,
            problem: None,
            _blur: blur,
        }
    }
}

impl Silentium {
    fn start_recording(&mut self, id: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if self.shortcuts_ui.recording.is_none() {
            shortcuts::suspend(cx);
        }
        self.shortcuts_ui.recording = Some(id);
        self.shortcuts_ui.problem = None;
        window.focus(&self.shortcuts_ui.focus);
        cx.notify();
    }

    /// Ends the wait and puts the keys back, as they are now.
    pub(crate) fn stop_recording(&mut self, cx: &mut Context<Self>) {
        if self.shortcuts_ui.recording.take().is_none() {
            return;
        }
        self.restore_shortcuts(cx);
        cx.notify();
    }

    /// Puts the keys in use in place, after the event that changed them is done.
    fn restore_shortcuts(&mut self, cx: &mut Context<Self>) {
        let changed = self.settings.keybindings.clone();
        cx.defer(move |cx| shortcuts::apply(&changed, cx));
    }

    fn change_shortcuts(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut settings::Keybindings),
    ) {
        edit(&mut self.settings.keybindings);
        self.settings.save();
        self.shortcuts_ui.problem = None;
        self.restore_shortcuts(cx);
        cx.notify();
    }

    fn on_shortcut_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.shortcuts_ui.recording else {
            return;
        };
        cx.stop_propagation();
        if ev.keystroke.key == "escape" {
            window.focus(&self.screen_focus);
            return self.stop_recording(cx);
        }
        let Some(keys) = shortcuts::record(&ev.keystroke) else {
            self.shortcuts_ui.problem = Some(Msg::ShortcutNeedsModifier);
            return cx.notify();
        };
        if shortcuts::taken_by(&keys, id, &self.settings.keybindings).is_some() {
            self.shortcuts_ui.problem = Some(Msg::ShortcutTaken);
            return cx.notify();
        }
        let shortcut = ALL.iter().find(|s| s.id == id).expect("a known shortcut");
        // The default key is not a change.
        let is_default = shortcut.defaults == [keys.as_str()];
        self.shortcuts_ui.recording = None;
        window.focus(&self.screen_focus);
        self.change_shortcuts(cx, |changed| {
            if is_default {
                changed.reset(id)
            } else {
                changed.set(id, &keys)
            }
        });
    }

    pub(super) fn shortcuts_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let any_changed = !self.settings.keybindings.is_empty();
        let reset_all = any_changed.then(|| {
            button_with(
                "shortcuts-reset-all",
                Some(Icon::RotateCcw),
                t(Msg::ResetAllShortcuts),
                handler(|this, _, cx| this.change_shortcuts(cx, |changed| changed.reset_all())),
                cx,
            )
        });
        let groups: Vec<AnyElement> = Group::ALL
            .into_iter()
            .map(|group| {
                let rows = ALL
                    .iter()
                    .filter(|s| s.group == group)
                    .map(|s| self.shortcut_row(s, cx))
                    .collect();
                section(t(group.title()), rows)
            })
            .collect();
        let problem = self.shortcuts_ui.problem;
        let colors = ui();
        div()
            .id("shortcuts-page")
            .track_focus(&self.shortcuts_ui.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.on_shortcut_key(ev, window, cx)
            }))
            .flex()
            .flex_col()
            .gap_6()
            .children(reset_all.map(|b| div().flex().justify_end().child(b)))
            .children(groups)
            .child(match problem {
                Some(msg) => div()
                    .px_1()
                    .text_xs()
                    .text_color(rgb(colors.accent))
                    .child(t(msg))
                    .into_any_element(),
                None => note(t(Msg::ShortcutsNote)),
            })
            .into_any_element()
    }

    fn shortcut_row(&self, shortcut: &'static Shortcut, cx: &mut Context<Self>) -> AnyElement {
        let colors = ui();
        let id = shortcut.id;
        let recording = self.shortcuts_ui.recording == Some(id);
        let changed = shortcut.is_changed(&self.settings.keybindings);
        let keys = shortcut.keys(&self.settings.keybindings);
        let faint = |text: &'static str| {
            div()
                .text_sm()
                .text_color(rgb(if recording {
                    colors.accent
                } else {
                    colors.muted
                }))
                .child(text)
                .into_any_element()
        };
        let shown = if recording {
            faint(t(Msg::PressKeys))
        } else if keys.is_empty() {
            faint(t(Msg::NoShortcut))
        } else {
            div()
                .flex()
                .items_center()
                .gap_2()
                .children(keys.iter().enumerate().flat_map(|(ix, k)| {
                    let or = (ix > 0).then(|| faint(t(Msg::Or)));
                    or.into_iter().chain([keycaps(shortcuts::caps(k))])
                }))
                .into_any_element()
        };
        let chip = div()
            .id(SharedString::from(format!("shortcut-{id}")))
            .min_w(px(120.))
            .h(px(34.))
            .px_3()
            .flex()
            .items_center()
            .justify_end()
            .rounded_lg()
            .border_1()
            .border_color(rgb(if recording {
                colors.ring
            } else {
                colors.border
            }))
            .bg(rgb(colors.bg))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(colors.hover)))
            .on_click(cx.listener(move |this, _, window, cx| this.start_recording(id, window, cx)))
            .child(shown);
        let reset = changed.then(|| {
            icon_button(format!("shortcut-reset-{id}"), Icon::RotateCcw, 26., 14.).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.change_shortcuts(cx, |changed| changed.reset(id))
                }),
            )
        });
        div()
            .px_4()
            .min_h(px(52.))
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(t(shortcut.label)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .children(reset)
                    .child(chip),
            )
            .into_any_element()
    }
}
