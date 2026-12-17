//! How the user's shell is started: where, and which program.
//!
//! - `terminfo`: a terminfo entry whose `clear` also wipes the scrollback

#[cfg(unix)]
mod terminfo;

use std::path::PathBuf;

use alacritty_terminal::tty;

/// Where a new shell starts. Launched from a terminal, the app inherits that
/// directory, so the shell opens there. Launched from the Dock, Spotlight or
/// Finder, the app's directory is `/`, so the shell opens in the home directory.
pub(super) fn start_dir(cwd: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    cwd.filter(|dir| dir.parent().is_some() && dir.is_dir())
        .or(home)
}

/// The shell that starts in every tab: `$SHELL`, or zsh when it is not set;
/// on Windows, PowerShell.
pub fn program() -> String {
    if cfg!(windows) {
        return "powershell.exe".into();
    }
    std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into())
}

/// How one shell starts. The terminal knows nothing about profiles; whoever
/// opens a tab says what to run.
#[derive(Clone, PartialEq, Debug)]
pub struct Launch {
    /// The program to run; `$SHELL` when `None`.
    pub program: Option<String>,
    pub args: Vec<String>,
    /// Where to start; the launch directory, or home, when `None` or when it
    /// is not a directory. A leading `~` is the home directory.
    pub dir: Option<String>,
    /// Set in the shell on top of the environment it inherits.
    pub env: Vec<(String, String)>,
}

impl Default for Launch {
    fn default() -> Self {
        Self {
            program: None,
            // A login shell where there is such a thing.
            args: if cfg!(windows) {
                Vec::new()
            } else {
                vec!["-l".into()]
            },
            dir: None,
            env: Vec::new(),
        }
    }
}

impl Launch {
    /// The program that will run.
    pub fn program(&self) -> String {
        self.program.clone().unwrap_or_else(program)
    }

    /// The name of the program, without its directory.
    pub fn program_name(&self) -> String {
        self.program()
            .rsplit(['/', '\\'])
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("shell")
            .to_owned()
    }
}

/// `~` and `~/x` in a directory the user typed.
pub(super) fn expand_home(dir: &str, home: Option<PathBuf>) -> PathBuf {
    match (dir.strip_prefix('~'), home) {
        (Some(""), Some(home)) => home,
        (Some(rest), Some(home)) if rest.starts_with('/') => {
            home.join(rest.trim_start_matches('/'))
        }
        _ => PathBuf::from(dir),
    }
}

/// Options for the PTY. On unix the program runs directly: the library's
/// default on macOS goes through `/usr/bin/login`, which prints a "Last
/// login" banner on every start.
pub(super) fn options(launch: &Launch) -> tty::Options {
    let home = std::env::home_dir();
    let asked = launch
        .dir
        .as_deref()
        .map(str::trim)
        .filter(|dir| !dir.is_empty())
        .map(|dir| expand_home(dir, home.clone()))
        .filter(|dir| dir.is_dir());
    #[allow(unused_mut)]
    let mut options = tty::Options {
        working_directory: asked.or_else(|| start_dir(std::env::current_dir().ok(), home)),
        ..Default::default()
    };
    options.env.extend(launch.env.iter().cloned());
    #[cfg(unix)]
    {
        if let Some(dir) = terminfo::dir() {
            options
                .env
                .insert("TERMINFO".into(), dir.display().to_string());
        }
        options.shell = Some(tty::Shell::new(launch.program(), launch.args.clone()));
    }
    // Elsewhere the library starts the system's own shell, unless a profile
    // names a program.
    #[cfg(not(unix))]
    if let Some(program) = launch.program.clone() {
        options.shell = Some(tty::Shell::new(program, launch.args.clone()));
    }
    options
}

#[cfg(test)]
mod tests;
