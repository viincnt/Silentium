//! Terminal backend: spawns a shell in a PTY and keeps the grid
//! state through `alacritty_terminal`. Knows nothing about the UI.

use std::{fs::File, sync::Arc};

use super::{
    process,
    shell::{self, Launch},
};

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
    /// A handle on the PTY's master side, to ask which program is in front.
    master: Option<File>,
    cols: usize,
    rows: usize,
}

impl Session {
    /// Spawns what `launch` says, keeping `scrollback` lines of history.
    /// Returns the session and the event stream
    /// (wakeups, title changes, child exit...).
    pub fn spawn(
        launch: &Launch,
        scrollback: usize,
        cols: usize,
        rows: usize,
    ) -> std::io::Result<(Self, async_channel::Receiver<Event>)> {
        tty::setup_env();
        let (tx, rx) = async_channel::unbounded();
        let proxy = Proxy(tx);

        let term = Arc::new(FairMutex::new(Term::new(
            config(scrollback),
            &Size { cols, rows },
            proxy.clone(),
        )));

        let pty = tty::new(&shell::options(launch), window_size(cols, rows, 0, 0), 0)?;
        #[cfg(unix)]
        let master = pty.file().try_clone().ok();
        #[cfg(not(unix))]
        let master = None;
        let event_loop = EventLoop::new(term.clone(), proxy, pty, false, false)?;
        let sender = event_loop.channel();
        event_loop.spawn();

        Ok((
            Self {
                term,
                sender,
                master,
                cols,
                rows,
            },
            rx,
        ))
    }

    /// The name of the program in the foreground: the shell at its prompt, or
    /// the command running in it.
    pub fn foreground(&self) -> Option<String> {
        process::foreground_name(self.master.as_ref()?)
    }

    pub fn write(&self, bytes: impl Into<std::borrow::Cow<'static, [u8]>>) {
        let _ = self.sender.send(Msg::Input(bytes.into()));
    }

    /// Keeps `lines` of history from now on; history over that is dropped.
    pub fn set_scrollback(&self, lines: usize) {
        self.term.lock().set_options(config(lines));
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

/// The emulator's options: everything is the library's default but the
/// history and the cursor.
fn config(scrollback: usize) -> Config {
    Config {
        scrolling_history: scrollback,
        // A blinking block; programs can change it (DECSCUSR) and reset it.
        default_cursor_style: CursorStyle {
            shape: CursorShape::Block,
            blinking: true,
        },
        // The cursor of normal mode stays where it is put, and does not blink.
        vi_mode_cursor_style: Some(CursorStyle {
            shape: CursorShape::Block,
            blinking: false,
        }),
        ..Config::default()
    }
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
