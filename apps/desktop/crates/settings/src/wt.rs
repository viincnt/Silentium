//! The profiles of Windows Terminal, read from its `settings.json`, so the
//! shells a person already uses there are in Silentium too.
//!
//! Reading is plain text in, profiles out (`parse`), so it is tested on any
//! system; only finding the file (`find`) is about Windows.

use std::path::PathBuf;

use serde::Deserialize;

use crate::Profile;

/// What was read: the profiles worth having, and which one is the default.
#[derive(Debug, Default, PartialEq)]
pub struct Imported {
    pub profiles: Vec<Profile>,
    /// The name of the profile Windows Terminal opens first.
    pub default: Option<String>,
}

#[derive(Deserialize, Default)]
struct File {
    #[serde(rename = "defaultProfile")]
    default_profile: Option<String>,
    profiles: Option<Section>,
}

/// `profiles` is `{ "list": [...] }` now, and was the list itself before.
#[derive(Deserialize)]
#[serde(untagged)]
enum Section {
    Object {
        #[serde(default)]
        list: Vec<Entry>,
    },
    List(Vec<Entry>),
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Entry {
    guid: String,
    name: String,
    commandline: Option<String>,
    source: Option<String>,
    hidden: bool,
    #[serde(rename = "startingDirectory")]
    starting_directory: Option<String>,
}

/// Windows PowerShell and the Command Prompt are in every Windows Terminal
/// under these fixed ids, with no command line of their own.
const POWERSHELL: &str = "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}";
const CMD: &str = "{0caa0dad-35be-5f56-a8ff-afceeeaa6101}";

/// The profiles in the text of a `settings.json`, or `None` if it is not one.
pub fn parse(text: &str) -> Option<Imported> {
    let file: File = serde_json::from_str(&clean(text)).ok()?;
    let entries = match file.profiles? {
        Section::Object { list } | Section::List(list) => list,
    };
    let mut imported = Imported::default();
    for entry in &entries {
        if entry.hidden || entry.name.trim().is_empty() {
            continue;
        }
        let Some((program, args)) = command(entry) else {
            continue;
        };
        let mut profile = Profile::new(entry.name.trim());
        profile.icon = icon(&program, entry).into();
        profile.shell = program;
        profile.args = args;
        profile.dir = entry
            .starting_directory
            .clone()
            .unwrap_or_default()
            .replace("%USERPROFILE%", "~");
        if file.default_profile.as_deref() == Some(entry.guid.as_str()) {
            imported.default = Some(profile.name.clone());
        }
        imported.profiles.push(profile);
    }
    Some(imported)
}

/// The program and arguments a profile runs.
fn command(entry: &Entry) -> Option<(String, Vec<String>)> {
    if let Some(line) = entry
        .commandline
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        let mut parts = split(line).into_iter();
        let program = parts.next()?;
        return Some((program, parts.collect()));
    }
    match (entry.source.as_deref(), entry.guid.to_lowercase().as_str()) {
        (_, POWERSHELL) => Some(("powershell.exe".into(), Vec::new())),
        (_, CMD) => Some(("cmd.exe".into(), Vec::new())),
        (Some("Windows.Terminal.Wsl"), _) => Some((
            "wsl.exe".into(),
            vec!["-d".into(), entry.name.trim().into()],
        )),
        (Some("Windows.Terminal.PowershellCore"), _) => Some(("pwsh.exe".into(), Vec::new())),
        // Azure Cloud Shell and the like need the Windows Terminal itself.
        _ => None,
    }
}

fn icon(program: &str, entry: &Entry) -> &'static str {
    let program = program.to_lowercase();
    if program.contains("powershell") || program.contains("pwsh") {
        "powershell"
    } else if program.contains("bash") {
        "bash"
    } else if program.contains("wsl") {
        let name = entry.name.to_lowercase();
        if name.contains("ubuntu") {
            "ubuntu"
        } else if name.contains("debian") {
            "debian"
        } else {
            "linux"
        }
    } else if program.contains("cmd") {
        "windows11"
    } else {
        "terminal"
    }
}

/// A command line split at spaces, keeping what is in double quotes together.
fn split(line: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    parts.push(std::mem::take(&mut current));
                    any = false;
                }
            }
            c => {
                current.push(c);
                any = true;
            }
        }
    }
    if any {
        parts.push(current);
    }
    parts
}

/// The text as strict JSON: without `//` and `/* */` comments and without
/// the commas left before a closing bracket, which Windows Terminal allows.
fn clean(text: &str) -> String {
    let chars: Vec<char> = text.trim_start_matches('\u{feff}').chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut in_string = false;
    while i < chars.len() {
        let c = chars[i];
        if in_string {
            out.push(c);
            if c == '\\' && i + 1 < chars.len() {
                out.push(chars[i + 1]);
                i += 1;
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        } else if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
            continue;
        } else {
            out.push(c);
        }
        i += 1;
    }
    drop_trailing_commas(&out)
}

/// The text without the commas that come right before a closing bracket.
fn drop_trailing_commas(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut escaped = false;
    for (i, &c) in chars.iter().enumerate() {
        if in_string {
            in_string = escaped || c != '"';
            escaped = !escaped && c == '\\';
        } else if c == '"' {
            in_string = true;
        } else if c == ',' {
            let next = chars[i + 1..].iter().find(|c| !c.is_whitespace());
            if matches!(next, Some(']' | '}')) {
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// Where Windows Terminal keeps its settings, if it has any here.
pub fn find() -> Option<PathBuf> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    [
        "Packages/Microsoft.WindowsTerminal_8wekyb3d8bbwe/LocalState/settings.json",
        "Packages/Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe/LocalState/settings.json",
        "Microsoft/Windows Terminal/settings.json",
    ]
    .iter()
    .map(|path| local.join(path))
    .find(|path| path.is_file())
}

#[cfg(test)]
mod tests;
