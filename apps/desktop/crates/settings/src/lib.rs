//! What the user can change, and keeping it between runs.
//!
//! - `appearance`: the look of the window: theme, font, language, transparency
//! - `profiles`: how a tab starts its shell
//! - `terminal`: how the terminal behaves in every tab: its scrollback
//! - `updates`: whether to look for a newer release
//! - `keybindings`: the keyboard shortcuts the user changed
//! - `normal_keys`: the keys of normal mode the user changed
//!
//! The settings are one TOML file, `settings.toml`, in the config directory.
//! A missing file, or a key missing from it, means the default; a file that
//! cannot be read is kept aside (`settings.toml.broken`) and the defaults
//! are used, so a typo never costs the user the app.

pub mod appearance;
pub mod keybindings;
pub mod normal_keys;
pub mod profiles;
pub mod terminal;
pub mod updates;
pub mod wt;

use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

pub use appearance::Appearance;
pub use keybindings::Keybindings;
pub use normal_keys::NormalKeys;
pub use profiles::{EnvVar, Profile, Profiles, default_args};
pub use terminal::Terminal;
pub use updates::Updates;

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub appearance: Appearance,
    pub profiles: Profiles,
    pub terminal: Terminal,
    pub keybindings: Keybindings,
    pub normal_keys: NormalKeys,
    pub updates: Updates,
}

impl Settings {
    pub fn load() -> Self {
        Self::load_from(&storage::config_dir().join("settings.toml"))
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(text) = fs::read_to_string(path) else {
            let mut settings = Self::default();
            settings.import_windows_terminal();
            return settings;
        };
        match toml::from_str::<Self>(&text) {
            Ok(mut settings) => {
                settings.appearance.clamp();
                settings.profiles.clamp();
                settings.import_windows_terminal();
                settings.terminal.clamp();
                settings
            }
            Err(error) => {
                eprintln!(
                    "silentium: {} is not valid, using the defaults: {error}",
                    path.display()
                );
                let _ = fs::rename(path, path.with_extension("toml.broken"));
                Self::default()
            }
        }
    }

    /// On Windows, the first time, brings in the profiles of Windows
    /// Terminal. It is saved by the next `save`, which marks it as done.
    fn import_windows_terminal(&mut self) {
        if !cfg!(windows) || self.profiles.imported {
            return;
        }
        let imported = wt::find()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| wt::parse(&text));
        if let Some(imported) = imported {
            self.profiles.import(imported);
            self.profiles.clamp();
        }
    }

    pub fn save(&self) {
        self.save_to(&storage::config_dir().join("settings.toml"));
    }

    pub fn save_to(&self, path: &Path) {
        let text = toml::to_string_pretty(self).expect("settings are always writable");
        if let Err(error) = storage::write_atomic(path, &text) {
            eprintln!("silentium: could not save {}: {error}", path.display());
        }
    }
}

#[cfg(test)]
mod tests;
