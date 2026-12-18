//! The menu bar at the top of the screen (macOS): the app menu with About,
//! Settings and Quit, and the menus of what the window can do.
//!
//! The keys shown beside the items come from [`crate::shortcuts`]. Items are plain actions. The ones about the window ([`NewTab`], [`OpenSettings`]
//! and the like) are handled by the root view; the ones about the app
//! ([`Quit`], [`Hide`], [`OpenDocs`]) are handled here, with no window needed.

use gpui::{App, Menu, MenuItem, SystemMenuType};
use settings::Keybindings;

use crate::{
    app::{
        CheckUpdates, CloseTab, Hide, HideOthers, NewTab, NextTab, OpenAbout, OpenDocs,
        OpenSettings, PrevTab, Quit, SITE_URL, ToggleDebugHud, ToggleNormalMode,
    },
    shortcuts,
};
use i18n::{Msg, t};

/// Sets up the app-wide actions, the keys and the menus.
pub fn install(changed: &Keybindings, cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &OpenDocs, cx| cx.open_url(&format!("{SITE_URL}/docs")));
    shortcuts::apply(changed, cx);
}

/// Builds the menus again, in the language in use.
pub fn set_menus(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: "Silentium".into(),
            items: vec![
                MenuItem::action(t(Msg::KeyOpenAbout), OpenAbout),
                MenuItem::action(format!("{}…", t(Msg::CheckForUpdates)), CheckUpdates),
                MenuItem::separator(),
                MenuItem::action(format!("{}…", t(Msg::Settings)), OpenSettings),
                MenuItem::separator(),
                MenuItem::os_submenu("Services", SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action(t(Msg::KeyHide), Hide),
                MenuItem::action(t(Msg::KeyHideOthers), HideOthers),
                MenuItem::separator(),
                MenuItem::action(t(Msg::KeyQuit), Quit),
            ],
        },
        Menu {
            name: "File".into(),
            items: vec![
                MenuItem::action(t(Msg::KeyNewTab), NewTab),
                MenuItem::action(t(Msg::KeyCloseTab), CloseTab),
            ],
        },
        Menu {
            name: "Window".into(),
            items: vec![
                MenuItem::action(t(Msg::KeyNextTab), NextTab),
                MenuItem::action(t(Msg::KeyPrevTab), PrevTab),
                MenuItem::separator(),
                MenuItem::action(t(Msg::KeyNormalMode), ToggleNormalMode),
                MenuItem::action(t(Msg::KeyDebugHud), ToggleDebugHud),
            ],
        },
        Menu {
            name: "Help".into(),
            items: vec![MenuItem::action(t(Msg::Docs), OpenDocs)],
        },
    ]);
}
