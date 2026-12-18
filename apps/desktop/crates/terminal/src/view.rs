//! The terminal as a GPUI view. This file holds the state and composes the
//! element tree; the behavior is implemented in `input` and `display`.

use alacritty_terminal::event::Event;
use gpui::{Context, EventEmitter, FocusHandle, Pixels, Window, div, prelude::*, px, rgb};

use std::time::Duration;

use super::{
    backend::{Launch, Session},
    input::{Link, Normal},
};
use theme::look;

/// How often the foreground program is looked up.
const PROCESS_POLL: Duration = Duration::from_millis(500);

/// What a terminal tells whoever owns it.
pub enum TerminalEvent {
    /// The program set a title (`Some`) or asked to reset it (`None`).
    Title(Option<String>),
    /// The program in the foreground changed (`None` when it is unknown).
    Process(Option<String>),
    /// The shell exited.
    Exited,
}

impl EventEmitter<TerminalEvent> for TerminalView {}

pub struct TerminalView {
    pub(super) session: Session,
    pub focus: FocusHandle,
    pub(super) cell_w: Pixels,
    pub(super) scroll_acc: f32,
    /// Height of the terminal area, used to map the scrollbar to pixels.
    pub(super) view_h: f32,
    /// Text being composed by the input method (a pending accent, for example).
    pub(super) marked: Option<String>,
    /// Blink phase: whether the cursor is drawn right now.
    pub(super) cursor_on: bool,
    /// Set by input so the cursor stays solid while typing.
    pub(super) keep_cursor_on: bool,
    /// Whether the window is active and this terminal has the keyboard focus.
    pub(super) focused: bool,
    /// The last focus state a program was told about (mode 1004).
    pub(super) reported_focus: bool,
    /// Set once the focus and window-activation observers are registered.
    pub(super) observing: bool,
    /// The code of the mouse button a program saw go down, until it comes up.
    pub(super) mouse_held: Option<u8>,
    /// The last cell a mouse event was reported for.
    pub(super) mouse_cell: Option<(usize, usize)>,
    /// The last foreground program reported to the owner.
    process: Option<String>,
    /// Where the mouse last was in the window.
    pub(super) mouse_pos: Option<gpui::Point<Pixels>>,
    /// The link under the mouse while Cmd is held: it is underlined.
    pub(super) link_hover: Option<Link>,
    /// The name of the program that started: the one asked for, or the
    /// user's shell when that one could not start.
    program_name: String,
    /// What normal mode keeps, when it is on.
    pub(super) normal: Option<Normal>,
    /// Which keys run which command of normal mode.
    pub(super) keymap: crate::input::Keymap,
    /// How long the last snapshot of the grid took, for the frame counter.
    pub(super) grid_time: std::cell::Cell<Duration>,
}

impl TerminalView {
    pub fn new(launch: &Launch, scrollback: usize, cx: &mut Context<Self>) -> Self {
        // A profile can name a program that is not there (a typo, or one
        // outside the PATH an app opened from the Finder gets). The tab still
        // opens, with the user's own shell.
        let (launch, spawned) = match Session::spawn(launch, scrollback, 80, 24) {
            Ok(spawned) => (launch.clone(), spawned),
            Err(err) => {
                eprintln!(
                    "could not start {}: {err}; starting $SHELL",
                    launch.program()
                );
                let fallback = Launch::default();
                let spawned = Session::spawn(&fallback, scrollback, 80, 24);
                (fallback, spawned.expect("failed to spawn the shell"))
            }
        };
        let (session, events) = spawned;

        cx.spawn(async move |this, cx| {
            while let Ok(event) = events.recv().await {
                let _ = this.update(cx, |this, cx| match event {
                    Event::PtyWrite(text) => this.session.write(text.into_bytes()),
                    Event::Title(title) => cx.emit(TerminalEvent::Title(Some(title))),
                    Event::ResetTitle => cx.emit(TerminalEvent::Title(None)),
                    Event::Exit | Event::ChildExit(_) => cx.emit(TerminalEvent::Exited),
                    _ => cx.notify(),
                });
            }
        })
        .detach();

        Self::start_blinking(cx);
        Self::watch_process(cx);

        Self {
            session,
            focus: cx.focus_handle(),
            marked: None,
            cursor_on: true,
            keep_cursor_on: false,
            cell_w: px(8.4),
            scroll_acc: 0.0,
            view_h: 1.0,
            focused: false,
            reported_focus: false,
            observing: false,
            mouse_held: None,
            mouse_cell: None,
            process: None,
            mouse_pos: None,
            link_hover: None,
            program_name: launch.program_name(),
            normal: None,
            keymap: crate::input::Keymap::new(|_| None),
            grid_time: std::cell::Cell::new(Duration::ZERO),
        }
    }

    /// Keeps `lines` of history from now on.
    pub fn set_scrollback(&mut self, lines: usize, cx: &mut Context<Self>) {
        self.session.set_scrollback(lines);
        cx.notify();
    }

    /// What the last snapshot of the grid took.
    pub fn grid_time(&self) -> Duration {
        self.grid_time.get()
    }

    /// The name of the program that started in this terminal.
    pub fn program_name(&self) -> &str {
        &self.program_name
    }

    /// Asks now and then which program is in the foreground; the PTY has no
    /// event for it. Tells the owner only when the answer changes.
    fn watch_process(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let update = this.update(cx, |this, cx| {
                    let process = this.session.foreground();
                    if process != this.process {
                        this.process = process.clone();
                        cx.emit(TerminalEvent::Process(process));
                    }
                });
                if update.is_err() {
                    break; // the view is gone
                }
                cx.background_executor().timer(PROCESS_POLL).await;
            }
        })
        .detach();
    }
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.observe_focus_once(window, cx);
        self.fit_to_window(window);
        let look = look();

        self.bind_input(div(), cx)
            .relative()
            .flex_1()
            .h_full()
            .p(px(look.pad))
            .flex()
            .flex_col()
            .overflow_hidden()
            .when(self.link_hover.is_some(), |d| d.cursor_pointer())
            .font_family(look.font_family.clone())
            .text_size(px(look.font_size))
            .text_color(rgb(look.foreground))
            .child(self.grid())
            .child(self.input_method(cx))
            .child(self.scrollbar(cx))
            .children(self.help_view())
            .children(self.normal_bar())
    }
}
