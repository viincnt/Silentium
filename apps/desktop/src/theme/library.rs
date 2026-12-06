//! The schemes the user saved, one `.toml` file each in the `themes` folder
//! of the config directory, next to the ones that come with the app.

use std::{fs, io, path::PathBuf};

use super::{builtin, scheme::Scheme};
use crate::settings::store;

fn dir() -> PathBuf {
    store::config_dir().join("themes")
}

/// `My Theme!` becomes `my-theme`, a name safe to use for a file.
pub fn file_stem(name: &str) -> String {
    let mut stem = String::new();
    for c in name.trim().chars() {
        if c.is_alphanumeric() {
            stem.extend(c.to_lowercase());
        } else if !stem.ends_with('-') && !stem.is_empty() {
            stem.push('-');
        }
    }
    stem.trim_end_matches('-').to_owned()
}

/// Every scheme: the built-in ones first, then the user's by name.
pub fn all() -> Vec<Scheme> {
    let mut user: Vec<Scheme> = fs::read_dir(dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "toml"))
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .filter_map(|text| Scheme::from_toml(&text).ok())
        .filter(|scheme| !builtin::is_builtin(&scheme.name))
        .collect();
    user.sort_by_key(|scheme| scheme.name.to_lowercase());
    let mut all = builtin::all();
    all.extend(user);
    all
}

/// Why a scheme could not be saved under a name.
#[derive(Debug, PartialEq, Eq)]
pub enum SaveError {
    /// There is nothing to name the file after.
    Empty,
    /// It would replace one of the schemes that come with the app.
    Builtin,
    Io,
}

/// Writes `scheme` as a user theme, replacing one with the same name.
pub fn save(scheme: &Scheme) -> Result<(), SaveError> {
    let stem = file_stem(&scheme.name);
    if stem.is_empty() {
        return Err(SaveError::Empty);
    }
    if builtin::is_builtin(&scheme.name) {
        return Err(SaveError::Builtin);
    }
    let write = || -> io::Result<()> {
        fs::create_dir_all(dir())?;
        store::write_atomic(&dir().join(format!("{stem}.toml")), &scheme.to_toml())
    };
    write().map_err(|_| SaveError::Io)
}

/// Removes a user theme. The built-in ones cannot be removed.
pub fn delete(name: &str) {
    if !builtin::is_builtin(name) {
        let _ = fs::remove_file(dir().join(format!("{}.toml", file_stem(name))));
    }
}

#[cfg(test)]
mod tests;
