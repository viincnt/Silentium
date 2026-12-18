//! The root view: owns the tabs and the window-level actions.

mod appearance;
mod hud;
mod launch;
mod material;
mod screens;
mod update_modal;

pub(crate) use appearance::{AppearanceUi, FontList, Notice, is_dark_appearance};
pub(crate) use screens::{
    ProfilesUi, SettingsPage, ShortcutsUi, UpdateState, UpdateUi, notes_view,
};

use std::time::Instant;

use gpui::{
    Context, Entity, FocusHandle, KeyDownEvent, MouseButton, MouseUpEvent, ScrollHandle,
    SharedString, Subscription, Window, actions, div, prelude::*, rgb,
};

use i18n::{Msg, t};
use popup::{self, Popup};
use settings::Settings;
use terminal::{TerminalEvent, TerminalView};
use theme::{backdrop, ui};

/// Where the website lives: the docs and the changelog.
pub(crate) const SITE_URL: &str = "https://usesilentium.vercel.app";
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

actions!(
    silentium,
    [
        NewTab,
        CloseTab,
        NextTab,
        PrevTab,
        OpenSettings,
        OpenAbout,
        OpenDocs,
        CheckUpdates,
        ToggleNormalMode,
        ToggleDebugHud,
        Quit,
        Hide,
        HideOthers
    ]
);

/// The dropdowns of the title bar.
#[derive(Clone, Copy)]
pub enum Menu {
    Chevron,
    App,
}

/// What a tab shows: a shell, or one of the app's own screens.
pub enum Content {
    Terminal(Entity<TerminalView>),
    Settings,
}

pub struct Tab {
    /// Stays with the tab when it moves; its place in the strip does not.
    pub id: usize,
    pub content: Content,
    /// What the tab shows: the title a program set, else the program in front.
    pub title: SharedString,
    /// The title a program asked for (OSC 0/2), until it resets it.
    program_title: Option<String>,
    /// The program in the foreground of the shell.
    process: Option<String>,
    /// What the tab says when nothing else does: the name of its shell.
    shell_title: SharedString,
    /// Listens to the terminal; screens have nothing to listen to.
    _subscription: Option<Subscription>,
}

impl Tab {
    fn refresh_title(&mut self) {
        self.title = match (&self.program_title, &self.process) {
            (Some(title), _) | (None, Some(title)) => title.clone().into(),
            (None, None) => self.shell_title.clone(),
        };
    }

    pub fn terminal(&self) -> Option<&Entity<TerminalView>> {
        match &self.content {
            Content::Terminal(terminal) => Some(terminal),
            Content::Settings => None,
        }
    }
}

pub struct Silentium {
    pub tabs: Vec<Tab>,
    pub active: usize,
    /// The menu of the chevron (a new tab, the profile settings).
    pub menu: Popup,
    /// The app menu (the button at the right of the title bar).
    pub app_menu: Popup,
    /// Scroll state of the tab strip, used to keep the active tab visible.
    pub tab_scroll: ScrollHandle,
    /// What the user chose, as it is on disk.
    pub(crate) settings: Settings,
    /// Whether the system is in dark mode (for `Mode::System`).
    pub(crate) system_dark: bool,
    /// What the Appearance page keeps while it is open.
    pub(crate) appearance_ui: AppearanceUi,
    /// What the Profiles page keeps while it is open.
    pub(crate) profiles_ui: ProfilesUi,
    pub(crate) shortcuts_ui: ShortcutsUi,
    pub(crate) update: UpdateUi,
    /// The dialog that tells a new release is out.
    pub(crate) update_modal: Popup,
    /// The frame counter, when it is on.
    pub(crate) hud: hud::Hud,
    /// Whether this window is the one the user is in, for how to tell them.
    pub(crate) window_active: bool,
    /// The page of the settings screen that is showing.
    pub(crate) settings_page: SettingsPage,
    /// The tab being dragged to a new place, by id.
    pub(crate) dragging_tab: Option<usize>,
    tab_ids: usize,
    /// Set when the active terminal should take keyboard focus on next render.
    focus_pending: bool,
    /// Keyboard focus when the active tab is a screen, so shortcuts still work.
    pub(crate) screen_focus: FocusHandle,
}

/// Which tab is active after `closed` was removed, leaving `remaining` tabs.
fn active_after_close(active: usize, closed: usize, remaining: usize) -> usize {
    let active = if closed < active { active - 1 } else { active };
    active.min(remaining.saturating_sub(1))
}

/// Which tab is active after the tab at `from` moved to `to`.
fn active_after_move(active: usize, from: usize, to: usize) -> usize {
    if active == from {
        to
    } else if from < active && to >= active {
        active - 1
    } else if from > active && to <= active {
        active + 1
    } else {
        active
    }
}

impl Silentium {
    pub fn new(
        settings: Settings,
        system_dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let screen_focus = cx.focus_handle();
        let mut this = Self {
            settings,
            system_dark,
            appearance_ui: AppearanceUi::new(window, screen_focus.clone(), cx),
            profiles_ui: ProfilesUi::new(window, cx),
            shortcuts_ui: ShortcutsUi::new(window, cx),
            update: UpdateUi::default(),
            update_modal: Popup::Closed,
            hud: hud::Hud::default(),
            window_active: window.is_window_active(),
            tabs: Vec::new(),
            active: 0,
            menu: Popup::Closed,
            app_menu: Popup::Closed,
            tab_scroll: ScrollHandle::new(),
            settings_page: SettingsPage::default(),
            dragging_tab: None,
            tab_ids: 0,
            focus_pending: true,
            screen_focus,
        };
        this.add_tab(cx);
        // The window's material, as the settings have it.
        this.refresh_look(window, cx);
        cx.observe_window_activation(window, |this, window, _| {
            this.window_active = window.is_window_active();
        })
        .detach();
        this.watch_for_updates(cx);
        this
    }

    /// A new tab with the default profile.
    pub fn add_tab(&mut self, cx: &mut Context<Self>) {
        let ix = self.settings.profiles.default_index();
        self.add_tab_with(ix, cx);
    }

    /// A new tab that starts the way the profile at `profile` says.
    pub fn add_tab_with(&mut self, profile: usize, cx: &mut Context<Self>) {
        let profiles = &self.settings.profiles;
        let launch = launch::launch_for(&profiles.list[profile.min(profiles.list.len() - 1)]);
        let scrollback = self.settings.terminal.scrollback;
        let terminal = cx.new(|cx| TerminalView::new(&launch, scrollback, cx));
        let keymap = self.normal_keymap();
        terminal.update(cx, |terminal, cx| terminal.set_normal_keymap(keymap, cx));
        let shell_title: SharedString = terminal.read(cx).program_name().to_owned().into();
        let subscription = cx.subscribe(&terminal, |this, terminal, event: &TerminalEvent, cx| {
            this.on_terminal_event(&terminal, event, cx);
        });
        let id = self.next_tab_id();
        self.tabs.push(Tab {
            id,
            content: Content::Terminal(terminal),
            title: shell_title.clone(),
            program_title: None,
            process: None,
            shell_title,
            _subscription: Some(subscription),
        });
        self.select_tab(self.tabs.len() - 1, cx);
    }

    /// The keys of normal mode in use: the defaults, and what the user changed.
    pub(crate) fn normal_keymap(&self) -> terminal::Keymap {
        terminal::Keymap::new(|id| self.settings.normal_keys.get(id).map(<[String]>::to_vec))
    }

    /// Puts the keys of normal mode in use in every terminal.
    pub(crate) fn apply_normal_keymap(&mut self, cx: &mut Context<Self>) {
        let keymap = self.normal_keymap();
        for terminal in self.tabs.iter().filter_map(Tab::terminal) {
            let keymap = keymap.clone();
            terminal.update(cx, |terminal, cx| terminal.set_normal_keymap(keymap, cx));
        }
    }

    /// Keeps `lines` of history in every tab, open or to come, and saves it.
    pub fn set_scrollback(&mut self, lines: usize, cx: &mut Context<Self>) {
        self.settings.terminal.scrollback = lines;
        self.settings.terminal.clamp();
        self.settings.save();
        let lines = self.settings.terminal.scrollback;
        for terminal in self.tabs.iter().filter_map(Tab::terminal) {
            terminal.update(cx, |terminal, cx| terminal.set_scrollback(lines, cx));
        }
        cx.notify();
    }

    fn popup_mut(&mut self, menu: Menu) -> &mut Popup {
        match menu {
            Menu::Chevron => &mut self.menu,
            Menu::App => &mut self.app_menu,
        }
    }

    /// Opens `menu` if it is closed (closing the other one), closes it if it is open.
    pub fn toggle_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        if self.popup_mut(menu).is_open() {
            return self.close_menu(menu, cx);
        }
        self.close_menu(
            match menu {
                Menu::Chevron => Menu::App,
                Menu::App => Menu::Chevron,
            },
            cx,
        );
        *self.popup_mut(menu) = Popup::Open;
        cx.notify();
    }

    /// Starts closing `menu`; it is removed once its exit has played.
    pub fn close_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        let popup = self.popup_mut(menu);
        if !popup.is_open() {
            return;
        }
        *popup = Popup::Closing;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(popup::EXIT).await;
            let _ = this.update(cx, |this, cx| {
                let popup = this.popup_mut(menu);
                if *popup == Popup::Closing {
                    *popup = Popup::Closed;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Opens the settings screen on `page`.
    pub fn open_settings_page(&mut self, page: SettingsPage, cx: &mut Context<Self>) {
        self.settings_page = page;
        self.open_settings(cx);
    }

    /// Opens the settings screen in a tab, or goes to it when it is already open.
    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.close_menu(Menu::App, cx);
        if let Some(ix) = self
            .tabs
            .iter()
            .position(|t| matches!(t.content, Content::Settings))
        {
            return self.select_tab(ix, cx);
        }
        let id = self.next_tab_id();
        self.tabs.push(Tab {
            id,
            content: Content::Settings,
            title: t(Msg::Settings).into(),
            program_title: None,
            process: None,
            shell_title: SharedString::default(),
            _subscription: None,
        });
        self.select_tab(self.tabs.len() - 1, cx);
    }

    pub fn select_tab(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix >= self.tabs.len() {
            return;
        }
        self.active = ix;
        self.close_menu(Menu::Chevron, cx);
        self.focus_pending = true;
        self.tab_scroll.scroll_to_item(ix);
        cx.notify();
    }

    pub fn close_tab(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix >= self.tabs.len() {
            return;
        }
        if self.tabs.len() == 1 {
            cx.quit();
            return;
        }
        self.tabs.remove(ix);
        self.active = active_after_close(self.active, ix, self.tabs.len());
        self.select_tab(self.active, cx);
    }

    fn next_tab_id(&mut self) -> usize {
        self.tab_ids += 1;
        self.tab_ids
    }

    /// The place of the tab with this id in the strip.
    pub fn tab_ix(&self, id: usize) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    /// Moves the tab at `from` so it ends up at `to`; the active tab stays the same tab.
    pub fn move_tab(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        if from == to || from >= self.tabs.len() || to >= self.tabs.len() {
            return;
        }
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        self.active = active_after_move(self.active, from, to);
        cx.notify();
    }

    fn cycle(&mut self, step: isize, cx: &mut Context<Self>) {
        let len = self.tabs.len() as isize;
        let next = (self.active as isize + step).rem_euclid(len) as usize;
        self.select_tab(next, cx);
    }

    fn on_terminal_event(
        &mut self,
        terminal: &Entity<TerminalView>,
        event: &TerminalEvent,
        cx: &mut Context<Self>,
    ) {
        let Some(ix) = self
            .tabs
            .iter()
            .position(|t| t.terminal() == Some(terminal))
        else {
            return;
        };
        match event {
            TerminalEvent::Title(title) => {
                let title = title.as_deref().map(str::trim).filter(|t| !t.is_empty());
                self.tabs[ix].program_title = title.map(str::to_owned);
                self.tabs[ix].refresh_title();
                cx.notify();
            }
            TerminalEvent::Process(process) => {
                self.tabs[ix].process = process.clone();
                self.tabs[ix].refresh_title();
                cx.notify();
            }
            TerminalEvent::Exited => self.close_tab(ix, cx),
        }
    }
}

impl Render for Silentium {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let started = Instant::now();
        if std::mem::take(&mut self.focus_pending) {
            let focus = match self.tabs[self.active].terminal() {
                Some(terminal) => terminal.read(cx).focus.clone(),
                None => self.screen_focus.clone(),
            };
            window.defer(cx, move |window, _| window.focus(&focus));
        }

        let menu = self
            .menu
            .is_open()
            .then(|| self.profile_menu_backdrop(cx).into_any_element());
        let app_menu = self
            .app_menu
            .is_shown()
            .then(|| self.app_menu(cx).into_any_element());

        let update_modal = self.update_modal_view(cx);
        let grid_time = self.tabs[self.active]
            .terminal()
            .map(|terminal| terminal.read(cx).grid_time())
            .unwrap_or_default();
        let hud = self.hud_view(grid_time);
        let content = match &self.tabs[self.active].content {
            Content::Terminal(terminal) => terminal.clone().into_any_element(),
            Content::Settings => self.settings_screen(window, cx).into_any_element(),
        };

        let root = div()
            .size_full()
            .flex()
            .flex_col()
            // The settings are drawn solid: only the terminal is see-through.
            .bg(match &self.tabs[self.active].content {
                Content::Settings => rgb(ui().bg).into(),
                Content::Terminal(_) => backdrop(),
            })
            .text_color(rgb(ui().text))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    if this.dragging_tab.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    if this.dragging_tab.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            // While the update dialog is open the keys are its own, before the
            // terminal can take them. Shortcuts of the app (Cmd) still work.
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if !ev.keystroke.modifiers.platform
                    && !ev.keystroke.modifiers.control
                    && this.update_modal_key(ev.keystroke.key.as_str(), cx)
                {
                    cx.stop_propagation();
                }
            }))
            .on_action(cx.listener(|this, _: &NewTab, _, cx| this.add_tab(cx)))
            .on_action(cx.listener(|this, _: &CloseTab, _, cx| this.close_tab(this.active, cx)))
            .on_action(cx.listener(|this, _: &NextTab, _, cx| this.cycle(1, cx)))
            .on_action(cx.listener(|this, _: &PrevTab, _, cx| this.cycle(-1, cx)))
            .on_action(cx.listener(|this, _: &ToggleNormalMode, _, cx| {
                if let Some(terminal) = this.tabs[this.active].terminal() {
                    terminal.update(cx, |terminal, cx| terminal.toggle_normal_mode(cx));
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleDebugHud, _, cx| this.toggle_hud(cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| this.open_settings(cx)))
            .on_action(cx.listener(|this, _: &CheckUpdates, _, cx| {
                this.open_settings_page(SettingsPage::About, cx);
                this.check_for_updates(true, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenAbout, _, cx| {
                this.open_settings_page(SettingsPage::About, cx)
            }))
            .child(self.titlebar(window, cx))
            .child(
                div()
                    // The focus lives here and not on the whole window: a
                    // focusable ancestor of the title bar takes every press
                    // for itself, and Windows then never sees the press on
                    // its buttons or its drag area.
                    .track_focus(&self.screen_focus)
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .overflow_hidden()
                    .child(content)
                    .children(hud)
                    .children(update_modal),
            )
            .children(menu)
            .children(app_menu);
        self.hud.frame(started, started.elapsed());
        root
    }
}

#[cfg(test)]
mod tests;
