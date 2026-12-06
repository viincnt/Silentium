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

/// The shell that starts in every tab: `$SHELL`, or zsh when it is not set.
pub fn program() -> String {
    std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into())
}

/// Options for the PTY: start in `start_dir`, and on unix run `$SHELL`
/// directly as a login shell. The library's default on macOS goes through
/// `/usr/bin/login`, which prints a "Last login" banner on every start.
pub(super) fn options() -> tty::Options {
    #[allow(unused_mut)]
    let mut options = tty::Options {
        working_directory: start_dir(std::env::current_dir().ok(), std::env::home_dir()),
        ..Default::default()
    };
    #[cfg(unix)]
    {
        if let Some(dir) = terminfo::dir() {
            options
                .env
                .insert("TERMINFO".into(), dir.display().to_string());
        }
        options.shell = Some(tty::Shell::new(program(), vec!["-l".into()]));
    }
    options
}

#[cfg(test)]
mod tests;
