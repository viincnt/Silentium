//! The keyboard shortcuts the user changed. A shortcut that is not here has
//! the key the app gives it; the app knows the names (ids) and the defaults,
//! this only keeps what was changed, as `settings.toml`'s `[keybindings]`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Keybindings {
    changed: BTreeMap<String, String>,
}

impl Keybindings {
    /// The keystroke chosen for the shortcut `id`, if it was changed.
    pub fn get(&self, id: &str) -> Option<&str> {
        self.changed.get(id).map(String::as_str)
    }

    pub fn set(&mut self, id: &str, keystroke: &str) {
        self.changed.insert(id.to_owned(), keystroke.to_owned());
    }

    /// Back to the default key.
    pub fn reset(&mut self, id: &str) {
        self.changed.remove(id);
    }

    pub fn reset_all(&mut self) {
        self.changed.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.changed.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_key_is_kept_until_it_is_reset() {
        let mut keys = Keybindings::default();
        assert_eq!(keys.get("new_tab"), None);
        keys.set("new_tab", "cmd-n");
        assert_eq!(keys.get("new_tab"), Some("cmd-n"));
        keys.reset("new_tab");
        assert!(keys.is_empty());
    }

    #[test]
    fn keybindings_round_trip_through_the_settings_file() {
        let mut settings = crate::Settings::default();
        settings.keybindings.set("quit", "cmd-shift-q");
        let text = toml::to_string_pretty(&settings).unwrap();
        assert!(text.contains("[keybindings]"));
        let back: crate::Settings = toml::from_str(&text).unwrap();
        assert_eq!(back, settings);
    }
}
