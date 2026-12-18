//! The app's own screens, shown in a tab instead of a shell.
//!
//! - `settings`: the settings screen, a sidebar of pages

mod settings;

pub(crate) use settings::{
    ProfilesUi, SettingsPage, ShortcutsUi, UpdateState, UpdateUi, notes_view,
};
