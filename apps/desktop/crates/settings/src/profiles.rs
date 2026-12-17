//! What the user chose about how a tab starts its shell: a list of named
//! profiles, one of them the default.
//!
//! Nothing here knows about the UI or the terminal; both read these types
//! and turn them into what they need.

use serde::{Deserialize, Serialize};

/// An environment variable a profile sets.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct EnvVar {
    pub name: String,
    pub value: String,
}

/// How one kind of tab starts.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// Shown in the menu; unique in the list.
    pub name: String,
    /// The program to run. Empty means `$SHELL`.
    pub shell: String,
    pub args: Vec<String>,
    /// Where it starts. Empty means where the app was opened, or home.
    pub dir: String,
    /// Set in every shell this profile starts.
    pub env: Vec<EnvVar>,
    /// The profile that comes with the app: it runs the shell of the system,
    /// and it cannot be deleted.
    pub builtin: bool,
    /// The name of an icon; the UI knows which it can draw, and draws a
    /// terminal for any other.
    pub icon: String,
    /// `#rrggbb`; `mono` for the color of the text; empty for the color of
    /// the icon's brand, or of the text when it has none.
    pub color: String,
}

/// A login shell where there is such a thing; nothing on Windows, where
/// `-l` means something else to every shell.
pub fn default_args() -> Vec<String> {
    if cfg!(windows) {
        Vec::new()
    } else {
        vec!["-l".into()]
    }
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "Default".into(),
            shell: String::new(),
            // A login shell, so it sees what the user set up for one.
            args: default_args(),
            dir: String::new(),
            env: Vec::new(),
            // A profile read from the file without the key is the user's: only
            // the one the app makes for itself is built in.
            builtin: false,
            icon: "terminal".into(),
            color: String::new(),
        }
    }
}

impl Profile {
    /// A profile of the user's own, with the defaults.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// The profile that comes with the app.
    pub fn builtin() -> Self {
        Self {
            builtin: true,
            ..Self::default()
        }
    }

    /// The arguments as one line, the way they are typed.
    pub fn args_line(&self) -> String {
        self.args.join(" ")
    }

    /// The arguments from a line typed by the user: split at spaces.
    pub fn parse_args(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profiles {
    /// The name of the profile a new tab uses.
    pub default: String,
    pub list: Vec<Profile>,
    /// The profiles of Windows Terminal have been brought in once; they are
    /// not brought in again, so the ones deleted here stay deleted.
    pub imported: bool,
}

impl Default for Profiles {
    fn default() -> Self {
        let profile = Profile::builtin();
        Self {
            default: profile.name.clone(),
            list: vec![profile],
            imported: false,
        }
    }
}

impl Profiles {
    /// Fixes what a file edited by hand can get wrong: no profile at all,
    /// empty or repeated names, a default that does not exist.
    pub fn clamp(&mut self) {
        if self.list.is_empty() {
            self.list.push(Profile::builtin());
        }
        if !self.list.iter().any(|p| p.builtin) {
            self.list[0].builtin = true;
        }
        let mut seen: Vec<String> = Vec::new();
        for profile in &mut self.list {
            let base = match profile.name.trim() {
                "" => "Profile",
                name => name,
            }
            .to_owned();
            profile.name = unique(&base, &seen);
            seen.push(profile.name.clone());
        }
        if self.index_of(&self.default).is_none() {
            self.default = self.list[0].name.clone();
        }
    }

    /// Adds the profiles read from Windows Terminal that are not here yet
    /// (by name), and makes its default the default. Returns how many came in.
    pub fn import(&mut self, imported: crate::wt::Imported) -> usize {
        let before = self.list.len();
        for profile in imported.profiles {
            if self.index_of(&profile.name).is_none() {
                self.list.push(profile);
            }
        }
        if let Some(name) = imported
            .default
            .filter(|name| self.index_of(name).is_some())
        {
            self.default = name;
        }
        self.imported = true;
        self.list.len() - before
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.list.iter().position(|p| p.name == name)
    }

    pub fn default_index(&self) -> usize {
        self.index_of(&self.default).unwrap_or(0)
    }

    /// Whether `name` is free for the profile at `ix` to take.
    pub fn name_is_free(&self, name: &str, ix: usize) -> bool {
        !name.trim().is_empty()
            && self
                .list
                .iter()
                .enumerate()
                .all(|(i, p)| i == ix || p.name != name)
    }

    /// Adds a profile with the defaults and a name that is not taken.
    /// Returns where it went.
    pub fn add(&mut self, name: &str) -> usize {
        let name = unique(name, &self.names());
        self.list.push(Profile::new(name));
        self.list.len() - 1
    }

    /// A copy of the profile at `ix`, right after it. Returns where it went.
    pub fn duplicate(&mut self, ix: usize) -> usize {
        let mut copy = self.list[ix].clone();
        copy.builtin = false;
        copy.name = unique(&format!("{} copy", copy.name), &self.names());
        self.list.insert(ix + 1, copy);
        ix + 1
    }

    /// Removes the profile at `ix`; the built-in one cannot go. If it was the
    /// default, the first one takes over. Returns whether it was removed.
    pub fn remove(&mut self, ix: usize) -> bool {
        if self.list.len() <= 1 || self.list.get(ix).is_none_or(|p| p.builtin) {
            return false;
        }
        let gone = self.list.remove(ix);
        if gone.name == self.default {
            self.default = self.list[0].name.clone();
        }
        true
    }

    /// Renames the profile at `ix`, and the default with it. Refused (false)
    /// when the name is empty or belongs to another profile.
    pub fn rename(&mut self, ix: usize, name: &str) -> bool {
        if !self.name_is_free(name, ix) {
            return false;
        }
        if self.list[ix].name == self.default {
            self.default = name.to_owned();
        }
        self.list[ix].name = name.to_owned();
        true
    }

    pub fn set_default(&mut self, ix: usize) {
        if let Some(profile) = self.list.get(ix) {
            self.default = profile.name.clone();
        }
    }

    fn names(&self) -> Vec<String> {
        self.list.iter().map(|p| p.name.clone()).collect()
    }
}

/// `base`, or `base 2`, `base 3`... the first that is not in `taken`.
fn unique(base: &str, taken: &[String]) -> String {
    let free = |name: &str| !taken.iter().any(|t| t == name);
    if free(base) {
        return base.to_owned();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|name| free(name))
        .expect("an unbounded range always finds a free name")
}

#[cfg(test)]
mod tests;
