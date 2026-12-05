//! Terminal backend: spawns the user's shell in a PTY and keeps the grid
//! state through `alacritty_terminal`. Knows nothing about the UI.

use std::{path::PathBuf, sync::Arc};

use alacritty_terminal::{
    event::{Event, EventListener, WindowSize},
    event_loop::{EventLoop, EventLoopSender, Msg},
    grid::Dimensions,
    sync::FairMutex,
    term::{Config, Term},
    tty,
    vte::ansi::{CursorShape, CursorStyle},
};

#[derive(Clone)]
pub struct Proxy(async_channel::Sender<Event>);

impl EventListener for Proxy {
    fn send_event(&self, event: Event) {
        let _ = self.0.try_send(event);
    }
}

struct Size {
    cols: usize,
    rows: usize,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows
    }
    fn screen_lines(&self) -> usize {
        self.rows
    }
    fn columns(&self) -> usize {
        self.cols
    }
}

pub struct Session {
    pub term: Arc<FairMutex<Term<Proxy>>>,
    sender: EventLoopSender,
    cols: usize,
    rows: usize,
}

impl Session {
    /// Spawns the default shell. Returns the session and the event stream
    /// (wakeups, title changes, child exit...).
    pub fn spawn(
        cols: usize,
        rows: usize,
    ) -> std::io::Result<(Self, async_channel::Receiver<Event>)> {
        tty::setup_env();
        let (tx, rx) = async_channel::unbounded();
        let proxy = Proxy(tx);

        let term = Arc::new(FairMutex::new(Term::new(
            Config {
                // A blinking block; programs can change it (DECSCUSR) and reset it.
                default_cursor_style: CursorStyle {
                    shape: CursorShape::Block,
                    blinking: true,
                },
                ..Config::default()
            },
            &Size { cols, rows },
            proxy.clone(),
        )));

        let pty = tty::new(&shell_options(), window_size(cols, rows, 0, 0), 0)?;
        let event_loop = EventLoop::new(term.clone(), proxy, pty, false, false)?;
        let sender = event_loop.channel();
        event_loop.spawn();

        Ok((
            Self {
                term,
                sender,
                cols,
                rows,
            },
            rx,
        ))
    }

    pub fn write(&self, bytes: impl Into<std::borrow::Cow<'static, [u8]>>) {
        let _ = self.sender.send(Msg::Input(bytes.into()));
    }

    /// Resizes the grid and the PTY. No-op when the size did not change.
    pub fn resize(&mut self, cols: usize, rows: usize, cell_w: u16, cell_h: u16) {
        if cols == 0 || rows == 0 || (cols, rows) == (self.cols, self.rows) {
            return;
        }
        self.cols = cols;
        self.rows = rows;
        self.term.lock().resize(Size { cols, rows });
        let _ = self
            .sender
            .send(Msg::Resize(window_size(cols, rows, cell_w, cell_h)));
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.sender.send(Msg::Shutdown);
    }
}

/// Where a new shell starts. Launched from a terminal, the app inherits that
/// directory, so the shell opens there. Launched from the Dock, Spotlight or
/// Finder, the app's directory is `/`, so the shell opens in the home directory.
fn start_dir(cwd: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    cwd.filter(|dir| dir.parent().is_some() && dir.is_dir())
        .or(home)
}

/// Options for the PTY: start in `start_dir`, and on unix run `$SHELL`
/// directly as a login shell. The library's default on macOS goes through
/// `/usr/bin/login`, which prints a "Last login" banner on every start.
fn shell_options() -> tty::Options {
    #[allow(unused_mut)]
    let mut options = tty::Options {
        working_directory: start_dir(std::env::current_dir().ok(), std::env::home_dir()),
        ..Default::default()
    };
    #[cfg(unix)]
    {
        if let Some(dir) = super::terminfo::dir() {
            options
                .env
                .insert("TERMINFO".into(), dir.display().to_string());
        }
        let program = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
        options.shell = Some(tty::Shell::new(program, vec!["-l".into()]));
    }
    options
}

fn window_size(cols: usize, rows: usize, cell_w: u16, cell_h: u16) -> WindowSize {
    WindowSize {
        num_lines: rows as u16,
        num_cols: cols as u16,
        cell_width: cell_w,
        cell_height: cell_h,
    }
}

#[cfg(test)]
mod tests;
