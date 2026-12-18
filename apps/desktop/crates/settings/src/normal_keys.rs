//! The keys of normal mode the user changed. A command that is not here has
//! the keys the terminal gives it; the terminal knows the names (ids) and the
//! defaults, this only keeps what was changed, as `settings.toml`'s
//! `[normal_keys]`. Each command has a list of key sequences (`"gg"`,
//! `"<c-d>"`): any of them runs it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NormalKeys {
    changed: BTreeMap<String, Vec<String>>,
}

impl NormalKeys {
    /// The sequences chosen for the command `id`, if they were changed.
    pub fn get(&self, id: &str) -> Option<&[String]> {
        self.changed.get(id).map(Vec::as_slice)
    }

    pub fn set(&mut self, id: &str, sequences: Vec<String>) {
        self.changed.insert(id.to_owned(), sequences);
    }

    /// Back to the default keys.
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
    fn changed_keys_are_kept_until_they_are_reset() {
        let mut keys = NormalKeys::default();
        assert_eq!(keys.get("down"), None);
        keys.set("down", vec!["n".into()]);
        assert_eq!(keys.get("down"), Some(&["n".to_owned()][..]));
        keys.reset("down");
        assert!(keys.is_empty());
    }

    #[test]
    fn they_round_trip_through_the_settings_file() {
        let mut settings = crate::Settings::default();
        settings
            .normal_keys
            .set("top", vec!["gg".into(), "<home>".into()]);
        let text = toml::to_string_pretty(&settings).unwrap();
        assert!(text.contains("[normal_keys]"), "{text}");
        let back: crate::Settings = toml::from_str(&text).unwrap();
        assert_eq!(back, settings);
    }
}
