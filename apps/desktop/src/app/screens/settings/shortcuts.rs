//! The Shortcuts page, in two tabs: the shortcuts of the app, and the keys of
//! normal mode. Click one, press the new keys, and it is changed (and
//! saved); Esc cancels. A key of the app is one press with Cmd, Ctrl or Alt;
//! a key of normal mode is one to three plain presses (`gg`, `<c-d>`), taken
//! when you stop typing for a moment.
//!
//! While the page waits for keys, the key bindings are taken away: a press
//! must reach the page, not run the action it is bound to.

use std::time::Duration;

use gpui::{
    AnyElement, Context, FocusHandle, FontWeight, KeyDownEvent, SharedString, Subscription, Window,
    div, prelude::*, px, rgb,
};
use lucide_static_svg::Icon;
use terminal::{NORMAL_COMMANDS, NormalCommand, NormalGroup};

use super::form::{button_with, handler, note, pick_handler, section};
use crate::{
    app::Silentium,
    shortcuts::{self, ALL, Group, Shortcut},
};
use i18n::{Msg, t};
use theme::ui;
use ui::{icon_button, keycaps, segmented};

/// How long a key of normal mode waits for the next one before it is taken.
const SEQUENCE_WAIT: Duration = Duration::from_millis(700);
/// The most keys one sequence can have.
const SEQUENCE_MAX: usize = 3;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    App,
    Normal,
}

/// What is waiting for keys.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Recording {
    App(&'static str),
    Normal(&'static str),
}

pub(crate) struct ShortcutsUi {
    tab: Tab,
    /// What is waiting for its new keys.
    recording: Option<Recording>,
    /// The keys of normal mode typed so far, while one is recorded.
    typed: Vec<String>,
    /// Counts the keys typed, so a wait that was overtaken knows it was.
    stamp: u64,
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
            tab: Tab::default(),
            recording: None,
            typed: Vec::new(),
            stamp: 0,
            focus,
            problem: None,
            _blur: blur,
        }
    }
}

impl Silentium {
    fn start_recording(&mut self, what: Recording, window: &mut Window, cx: &mut Context<Self>) {
        if self.shortcuts_ui.recording.is_none() {
            shortcuts::suspend(cx);
        }
        self.shortcuts_ui.recording = Some(what);
        self.shortcuts_ui.typed.clear();
        self.shortcuts_ui.problem = None;
        window.focus(&self.shortcuts_ui.focus);
        cx.notify();
    }

    /// Ends the wait and puts the keys back, as they are now.
    pub(crate) fn stop_recording(&mut self, cx: &mut Context<Self>) {
        if self.shortcuts_ui.recording.take().is_none() {
            return;
        }
        self.shortcuts_ui.typed.clear();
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

    fn change_normal_keys(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut settings::NormalKeys),
    ) {
        edit(&mut self.settings.normal_keys);
        self.settings.save();
        self.shortcuts_ui.problem = None;
        self.apply_normal_keymap(cx);
        cx.notify();
    }

    fn on_shortcut_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(recording) = self.shortcuts_ui.recording else {
            return;
        };
        cx.stop_propagation();
        if ev.keystroke.key == "escape" {
            window.focus(&self.screen_focus);
            return self.stop_recording(cx);
        }
        match recording {
            Recording::App(id) => self.record_app_key(id, ev, window, cx),
            Recording::Normal(id) => self.record_normal_key(id, ev, window, cx),
        }
    }

    fn record_app_key(
        &mut self,
        id: &'static str,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
        let is_default = shortcut.defaults() == [keys.as_str()];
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

    /// One more key of a sequence for normal mode; it is taken once typing stops.
    fn record_normal_key(
        &mut self,
        id: &'static str,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(token) = terminal::normal_token(&ev.keystroke) else {
            return;
        };
        let ui = &mut self.shortcuts_ui;
        ui.problem = None;
        if ui.typed.len() >= SEQUENCE_MAX {
            ui.problem = Some(Msg::NormalKeyTooLong);
            return cx.notify();
        }
        if ui.typed.is_empty()
            && token.len() == 1
            && token.starts_with(|c: char| ('1'..='9').contains(&c))
        {
            ui.problem = Some(Msg::NormalKeyDigit);
            return cx.notify();
        }
        ui.typed.push(token);
        ui.stamp += 1;
        let stamp = ui.stamp;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(SEQUENCE_WAIT).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.shortcuts_ui.stamp == stamp {
                    this.finish_normal_key(id, window, cx);
                }
            });
        })
        .detach();
    }

    /// Takes the keys typed as the keys of command `id`, if nothing else uses them.
    fn finish_normal_key(&mut self, id: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if self.shortcuts_ui.recording != Some(Recording::Normal(id)) {
            return;
        }
        let sequence = self.shortcuts_ui.typed.concat();
        let command = NORMAL_COMMANDS
            .iter()
            .find(|c| c.id == id)
            .expect("a known command");
        let taken = NORMAL_COMMANDS.iter().filter(|c| c.id != id).any(|other| {
            self.normal_sequences(other)
                .iter()
                .any(|theirs| command.clashes(&sequence, other, theirs))
        });
        if taken {
            self.shortcuts_ui.typed.clear();
            self.shortcuts_ui.problem = Some(Msg::NormalKeyTaken);
            return cx.notify();
        }
        let is_default = command.defaults == [sequence.as_str()];
        self.shortcuts_ui.recording = None;
        self.shortcuts_ui.typed.clear();
        window.focus(&self.screen_focus);
        self.restore_shortcuts(cx);
        self.change_normal_keys(cx, |changed| {
            if is_default {
                changed.reset(id)
            } else {
                changed.set(id, vec![sequence])
            }
        });
    }

    /// The sequences that run `command` now.
    fn normal_sequences(&self, command: &NormalCommand) -> Vec<String> {
        match self.settings.normal_keys.get(command.id) {
            Some(sequences) => sequences.to_vec(),
            None => command.defaults.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    pub(super) fn shortcuts_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let tab = self.shortcuts_ui.tab;
        let any_changed = match tab {
            Tab::App => !self.settings.keybindings.is_empty(),
            Tab::Normal => !self.settings.normal_keys.is_empty(),
        };
        let reset_all = any_changed.then(|| {
            button_with(
                "shortcuts-reset-all",
                Some(Icon::RotateCcw),
                t(Msg::ResetAllShortcuts),
                handler(move |this, _, cx| match tab {
                    Tab::App => this.change_shortcuts(cx, |changed| changed.reset_all()),
                    Tab::Normal => this.change_normal_keys(cx, |changed| changed.reset_all()),
                }),
                cx,
            )
        });
        let tabs = segmented(
            "shortcuts-tab",
            vec![
                SharedString::from(t(Msg::ShortcutsTabApp)),
                SharedString::from(t(Msg::ShortcutsTabNormal)),
            ],
            usize::from(tab == Tab::Normal),
            pick_handler(|this, ix, _, cx| {
                this.stop_recording(cx);
                this.shortcuts_ui.tab = if ix == 0 { Tab::App } else { Tab::Normal };
                this.shortcuts_ui.problem = None;
                cx.notify();
            }),
            cx,
        );
        let sections: Vec<AnyElement> = match tab {
            Tab::App => Group::ALL
                .into_iter()
                .map(|group| {
                    let rows = ALL
                        .iter()
                        .filter(|s| s.group == group && s.listed())
                        .map(|s| self.shortcut_row(s, cx))
                        .collect();
                    section(t(group.title()), rows)
                })
                .collect(),
            Tab::Normal => NormalGroup::ALL
                .into_iter()
                .map(|group| {
                    let rows = NORMAL_COMMANDS
                        .iter()
                        .filter(|c| c.group == group)
                        .map(|c| self.normal_row(c, cx))
                        .collect();
                    section(group.title(), rows)
                })
                .collect(),
        };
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
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(tabs)
                    .children(reset_all),
            )
            .children(sections)
            .child(match problem {
                Some(msg) => div()
                    .px_1()
                    .text_xs()
                    .text_color(rgb(colors.accent))
                    .child(t(msg))
                    .into_any_element(),
                None => note(t(match tab {
                    Tab::App => Msg::ShortcutsNote,
                    Tab::Normal => Msg::NormalKeysNote,
                })),
            })
            .into_any_element()
    }

    fn shortcut_row(&self, shortcut: &'static Shortcut, cx: &mut Context<Self>) -> AnyElement {
        let id = shortcut.id;
        let recording = self.shortcuts_ui.recording == Some(Recording::App(id));
        let keys = shortcut.keys(&self.settings.keybindings);
        let caps: Vec<Vec<String>> = keys.iter().map(|k| shortcuts::caps(k)).collect();
        self.row(
            format!("shortcut-{id}"),
            t(shortcut.label),
            &caps,
            recording,
            recording,
            t(Msg::PressKeys),
            shortcut.is_changed(&self.settings.keybindings),
            cx.listener(move |this, _, window, cx| {
                this.start_recording(Recording::App(id), window, cx)
            }),
            cx.listener(move |this, _, _, cx| {
                this.change_shortcuts(cx, |changed| changed.reset(id))
            }),
        )
    }

    fn normal_row(&self, command: &'static NormalCommand, cx: &mut Context<Self>) -> AnyElement {
        let id = command.id;
        let recording = self.shortcuts_ui.recording == Some(Recording::Normal(id));
        let caps: Vec<Vec<String>> = if recording && !self.shortcuts_ui.typed.is_empty() {
            vec![terminal::sequence_caps(&self.shortcuts_ui.typed.concat())]
        } else {
            self.normal_sequences(command)
                .iter()
                .map(|sequence| terminal::sequence_caps(sequence))
                .collect()
        };
        self.row(
            format!("normal-{id}"),
            command.label,
            &caps,
            recording,
            recording && self.shortcuts_ui.typed.is_empty(),
            t(Msg::PressKeysThenWait),
            self.settings.normal_keys.get(id).is_some(),
            cx.listener(move |this, _, window, cx| {
                this.start_recording(Recording::Normal(id), window, cx)
            }),
            cx.listener(move |this, _, _, cx| {
                this.change_normal_keys(cx, |changed| changed.reset(id))
            }),
        )
    }

    /// One line of the page: what it is, its keys (one cap group for each
    /// alternative), and the reset button when it was changed. While `waiting`
    /// the keys are replaced by `prompt`.
    #[allow(clippy::too_many_arguments)]
    fn row(
        &self,
        id: String,
        label: &str,
        keys: &[Vec<String>],
        recording: bool,
        waiting: bool,
        prompt: &'static str,
        changed: bool,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
        on_reset: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> AnyElement {
        let colors = ui();
        let active = waiting || recording;
        let faint = |text: &'static str| {
            div()
                .text_sm()
                .text_color(rgb(if waiting { colors.accent } else { colors.muted }))
                .child(text)
                .into_any_element()
        };
        let shown = if waiting {
            faint(prompt)
        } else if keys.is_empty() {
            faint(t(Msg::NoShortcut))
        } else {
            div()
                .flex()
                .items_center()
                .gap_2()
                .children(keys.iter().enumerate().flat_map(|(ix, caps)| {
                    let or = (ix > 0).then(|| faint(t(Msg::Or)));
                    or.into_iter().chain([keycaps(caps.clone())])
                }))
                .into_any_element()
        };
        let chip = div()
            .id(SharedString::from(id.clone()))
            .min_w(px(120.))
            .h(px(34.))
            .px_3()
            .flex()
            .items_center()
            .justify_end()
            .rounded_lg()
            .border_1()
            .border_color(rgb(if active { colors.ring } else { colors.border }))
            .bg(rgb(colors.bg))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(colors.hover)))
            .on_click(on_click)
            .child(shown);
        let reset = changed.then(|| {
            icon_button(format!("{id}-reset"), Icon::RotateCcw, 26., 14.).on_click(on_reset)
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
                    .child(label.to_owned()),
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
