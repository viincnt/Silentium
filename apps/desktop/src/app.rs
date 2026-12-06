//! The root view: owns the tabs and the window-level actions.

mod screens;

pub(crate) use screens::SettingsPage;

use gpui::{
    Context, Entity, FocusHandle, ScrollHandle, SharedString, Subscription, Window, actions, div,
    prelude::*, rgb,
};

use crate::{
    i18n::{Msg, t},
    terminal::{TerminalEvent, TerminalView, shell_program},
    theme::{BG, TEXT},
};

/// Where the website lives: the docs and the changelog.
pub(crate) const SITE_URL: &str = "https://usesilentium.vercel.app";
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

actions!(silentium, [NewTab, CloseTab, NextTab, PrevTab]);

/// What a tab shows: a shell, or one of the app's own screens.
pub enum Content {
    Terminal(Entity<TerminalView>),
    Settings,
}

pub struct Tab {
    pub content: Content,
    pub title: SharedString,
    /// Listens to the terminal; screens have nothing to listen to.
    _subscription: Option<Subscription>,
}

impl Tab {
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
    /// Whether the "all tabs" list (the chevron) is open.
    pub menu_open: bool,
    /// Whether the app menu (the button at the right of the title bar) is open.
    pub app_menu_open: bool,
    /// Scroll state of the tab strip, used to keep the active tab visible.
    pub tab_scroll: ScrollHandle,
    /// The page of the settings screen that is showing.
    pub(crate) settings_page: SettingsPage,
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

fn default_title() -> SharedString {
    shell_program()
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or("shell")
        .to_owned()
        .into()
}

impl Silentium {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            tabs: Vec::new(),
            active: 0,
            menu_open: false,
            app_menu_open: false,
            tab_scroll: ScrollHandle::new(),
            settings_page: SettingsPage::default(),
            focus_pending: true,
            screen_focus: cx.focus_handle(),
        };
        this.add_tab(cx);
        this
    }

    pub fn add_tab(&mut self, cx: &mut Context<Self>) {
        let terminal = cx.new(TerminalView::new);
        let subscription = cx.subscribe(&terminal, |this, terminal, event: &TerminalEvent, cx| {
            this.on_terminal_event(&terminal, event, cx);
        });
        self.tabs.push(Tab {
            content: Content::Terminal(terminal),
            title: default_title(),
            _subscription: Some(subscription),
        });
        self.select_tab(self.tabs.len() - 1, cx);
    }

    /// Opens the settings screen on `page`.
    pub fn open_settings_page(&mut self, page: SettingsPage, cx: &mut Context<Self>) {
        self.settings_page = page;
        self.open_settings(cx);
    }

    /// Opens the settings screen in a tab, or goes to it when it is already open.
    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.app_menu_open = false;
        if let Some(ix) = self
            .tabs
            .iter()
            .position(|t| matches!(t.content, Content::Settings))
        {
            return self.select_tab(ix, cx);
        }
        self.tabs.push(Tab {
            content: Content::Settings,
            title: t(Msg::Settings).into(),
            _subscription: None,
        });
        self.select_tab(self.tabs.len() - 1, cx);
    }

    pub fn select_tab(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix >= self.tabs.len() {
            return;
        }
        self.active = ix;
        self.menu_open = false;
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
                self.tabs[ix].title = title.map_or_else(default_title, |t| t.to_owned().into());
                cx.notify();
            }
            TerminalEvent::Exited => self.close_tab(ix, cx),
        }
    }
}

impl Render for Silentium {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.focus_pending) {
            let focus = match self.tabs[self.active].terminal() {
                Some(terminal) => terminal.read(cx).focus.clone(),
                None => self.screen_focus.clone(),
            };
            window.defer(cx, move |window, _| window.focus(&focus));
        }

        let menu = self
            .menu_open
            .then(|| self.profile_menu_backdrop(cx).into_any_element());
        let app_menu = self
            .app_menu_open
            .then(|| self.app_menu(cx).into_any_element());

        let content = match &self.tabs[self.active].content {
            Content::Terminal(terminal) => terminal.clone().into_any_element(),
            Content::Settings => self.settings_screen(cx).into_any_element(),
        };

        div()
            .track_focus(&self.screen_focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .on_action(cx.listener(|this, _: &NewTab, _, cx| this.add_tab(cx)))
            .on_action(cx.listener(|this, _: &CloseTab, _, cx| this.close_tab(this.active, cx)))
            .on_action(cx.listener(|this, _: &NextTab, _, cx| this.cycle(1, cx)))
            .on_action(cx.listener(|this, _: &PrevTab, _, cx| this.cycle(-1, cx)))
            .child(self.titlebar(cx))
            .child(div().flex_1().flex().overflow_hidden().child(content))
            .children(menu)
            .children(app_menu)
    }
}

#[cfg(test)]
mod tests;
