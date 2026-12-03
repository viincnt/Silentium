//! The terminal as a GPUI view: draws the grid, handles keyboard, scroll,
//! selection and clipboard.

use alacritty_terminal::{
    event::Event,
    grid::{Dimensions, Scroll},
    index::{Column, Point, Side},
    selection::{Selection, SelectionType},
    term::{TermMode, cell::Flags, viewport_to_point},
    vte::ansi::CursorShape,
};
use gpui::{
    ClipboardItem, Context, FocusHandle, FontWeight, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, ScrollWheelEvent, SharedString, Window, div, font, prelude::*, px, rgb,
};

use super::{
    keys::{arrow_bytes, key_bytes},
    session::Session,
};
use crate::theme::{
    self, BG, FONT_SIZE, LINE_H, MONO, PAD, SCROLLBAR, SELECTION, TEXT, TITLEBAR_H,
};

/// A run of cells in one row that share the same style.
struct Run {
    text: String,
    fg: u32,
    bg: u32,
    bold: bool,
    italic: bool,
    underline: bool,
}

pub struct TerminalView {
    session: Session,
    pub focus: FocusHandle,
    cell_w: Pixels,
    scroll_acc: f32,
    /// Height of the terminal area, used to map the scrollbar to pixels.
    view_h: f32,
}

impl TerminalView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (session, events) = Session::spawn(80, 24).expect("failed to spawn the shell");

        cx.spawn(async move |this, cx| {
            while let Ok(event) = events.recv().await {
                let _ = this.update(cx, |this, cx| match event {
                    Event::PtyWrite(text) => this.session.write(text.into_bytes()),
                    Event::Exit | Event::ChildExit(_) => cx.quit(),
                    _ => cx.notify(),
                });
            }
        })
        .detach();

        Self {
            session,
            focus: cx.focus_handle(),
            cell_w: px(8.4),
            scroll_acc: 0.0,
            view_h: 1.0,
        }
    }

    // ---- input ----------------------------------------------------------

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        if k.modifiers.platform {
            match k.key.as_str() {
                "c" => self.copy(cx),
                "v" => self.paste(cx),
                _ => {}
            }
            return;
        }

        let app_cursor = self
            .session
            .term
            .lock()
            .mode()
            .contains(TermMode::APP_CURSOR);
        if let Some(bytes) = key_bytes(k, app_cursor) {
            {
                let mut term = self.session.term.lock();
                term.selection = None;
                term.scroll_display(Scroll::Bottom);
            }
            self.session.write(bytes);
            cx.notify();
        }
    }

    fn copy(&self, cx: &mut Context<Self>) {
        if let Some(text) = self.session.term.lock().selection_to_string() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let bracketed = self
            .session
            .term
            .lock()
            .mode()
            .contains(TermMode::BRACKETED_PASTE);
        let bytes = if bracketed {
            format!("\x1b[200~{text}\x1b[201~").into_bytes()
        } else {
            text.replace("\r\n", "\r").replace('\n', "\r").into_bytes()
        };
        self.session.term.lock().scroll_display(Scroll::Bottom);
        self.session.write(bytes);
    }

    fn on_scroll(&mut self, ev: &ScrollWheelEvent, cx: &mut Context<Self>) {
        self.scroll_acc += f32::from(ev.delta.pixel_delta(px(LINE_H)).y) / LINE_H;
        let lines = self.scroll_acc.trunc() as i32;
        if lines == 0 {
            return;
        }
        self.scroll_acc -= lines as f32;

        let mut term = self.session.term.lock();
        let mode = *term.mode();
        if mode.contains(TermMode::ALT_SCREEN) && mode.contains(TermMode::ALTERNATE_SCROLL) {
            drop(term);
            for _ in 0..lines.unsigned_abs() {
                self.session.write(arrow_bytes(lines > 0));
            }
        } else {
            term.scroll_display(Scroll::Delta(lines));
            drop(term);
            cx.notify();
        }
    }

    // ---- selection ------------------------------------------------------

    /// Grid cell (and which half of it) under a window position.
    fn cell_at(&self, pos: gpui::Point<Pixels>) -> (Point, Side) {
        let x = f32::from(pos.x - px(PAD)).max(0.0);
        let y = f32::from(pos.y - px(TITLEBAR_H + PAD)).max(0.0);
        let cw = f32::from(self.cell_w);

        let term = self.session.term.lock();
        let col = ((x / cw) as usize).min(term.columns() - 1);
        let row = ((y / LINE_H) as usize).min(term.screen_lines() - 1);
        let side = if x % cw < cw / 2.0 {
            Side::Left
        } else {
            Side::Right
        };
        let point = viewport_to_point(term.grid().display_offset(), Point::new(row, Column(col)));
        (point, side)
    }

    fn on_mouse_down(&mut self, ev: &MouseDownEvent, cx: &mut Context<Self>) {
        let (point, side) = self.cell_at(ev.position);
        let kind = match ev.click_count {
            2 => SelectionType::Semantic,
            3 => SelectionType::Lines,
            _ => SelectionType::Simple,
        };
        self.session.term.lock().selection = Some(Selection::new(kind, point, side));
        cx.notify();
    }

    fn on_mouse_move(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        if ev.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let (point, side) = self.cell_at(ev.position);
        if let Some(sel) = self.session.term.lock().selection.as_mut() {
            sel.update(point, side);
            cx.notify();
        }
    }

    // ---- scrollbar ------------------------------------------------------

    /// Thumb position and size as fractions of the track, or `None` when
    /// there is no history to scroll through.
    fn thumb(&self) -> Option<(f32, f32)> {
        let term = self.session.term.lock();
        let history = term.history_size();
        if history == 0 {
            return None;
        }
        let screen = term.screen_lines() as f32;
        let total = history as f32 + screen;
        let offset = term.grid().display_offset() as f32;
        Some(((history as f32 - offset) / total, screen / total))
    }

    /// Scrolls so the thumb is centered on window `y` (used by click and drag).
    fn scroll_to_y(&mut self, y: Pixels, cx: &mut Context<Self>) {
        let mut term = self.session.term.lock();
        let history = term.history_size() as f32;
        if history == 0.0 {
            return;
        }
        let screen = term.screen_lines() as f32;
        let total = history + screen;
        let frac = ((f32::from(y) - TITLEBAR_H) / self.view_h).clamp(0.0, 1.0);
        let top = frac - screen / total / 2.0;
        let target = (history - top * total).clamp(0.0, history);
        let current = term.grid().display_offset() as f32;
        term.scroll_display(Scroll::Delta((target - current).round() as i32));
        drop(term);
        cx.notify();
    }

    // ---- drawing --------------------------------------------------------

    /// Measures one cell and fits the grid (and the PTY) to the window.
    fn fit_to_window(&mut self, window: &Window) {
        let text_system = window.text_system();
        let font_id = text_system.resolve_font(&font(MONO));
        self.cell_w = text_system
            .advance(font_id, px(FONT_SIZE), 'm')
            .map(|s| s.width)
            .unwrap_or(px(8.4));

        let view = window.viewport_size();
        let cols = ((view.width - px(2. * PAD)) / self.cell_w).floor() as usize;
        let rows = ((view.height - px(TITLEBAR_H + 2. * PAD)) / px(LINE_H)).floor() as usize;
        self.session
            .resize(cols, rows, f32::from(self.cell_w) as u16, LINE_H as u16);
    }

    /// Groups the visible cells into styled runs, row by row.
    fn snapshot(&self) -> Vec<Vec<Run>> {
        let term = self.session.term.lock();
        let content = term.renderable_content();
        let offset = content.display_offset as i32;
        let cursor = content.cursor;
        let mut grid: Vec<Vec<Run>> = (0..term.screen_lines()).map(|_| Vec::new()).collect();

        for cell in content.display_iter {
            if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                continue;
            }
            let Some(row) = grid.get_mut((cell.point.line.0 + offset) as usize) else {
                continue;
            };
            let mut fg = theme::resolve(cell.fg, content.colors);
            let mut bg = theme::resolve(cell.bg, content.colors);
            if cell.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut bg);
            }
            if cell.point == cursor.point && cursor.shape != CursorShape::Hidden {
                std::mem::swap(&mut fg, &mut bg);
            }
            if content.selection.is_some_and(|s| s.contains(cell.point)) {
                bg = SELECTION;
            }
            let ch = if cell.flags.contains(Flags::HIDDEN) {
                ' '
            } else {
                cell.c
            };
            let bold = cell.flags.contains(Flags::BOLD);
            let italic = cell.flags.contains(Flags::ITALIC);
            let underline = cell.flags.intersects(Flags::ALL_UNDERLINES);

            match row.last_mut() {
                Some(r)
                    if (r.fg, r.bg, r.bold, r.italic, r.underline)
                        == (fg, bg, bold, italic, underline) =>
                {
                    r.text.push(ch)
                }
                _ => row.push(Run {
                    text: ch.to_string(),
                    fg,
                    bg,
                    bold,
                    italic,
                    underline,
                }),
            }
        }
        grid
    }
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.fit_to_window(window);

        let lines = self.snapshot().into_iter().map(|runs| {
            div()
                .flex()
                .flex_none()
                .h(px(LINE_H))
                .children(runs.into_iter().map(|r| {
                    div()
                        .flex_none()
                        .whitespace_nowrap()
                        .text_color(rgb(r.fg))
                        .when(r.bg != BG, |d| d.bg(rgb(r.bg)))
                        .when(r.bold, |d| d.font_weight(FontWeight::BOLD))
                        .when(r.italic, |d| d.italic())
                        .when(r.underline, |d| d.underline())
                        .child(SharedString::from(r.text))
                }))
        });

        let thumb = self.thumb().map(|(top, height)| {
            let track = self.view_h;
            div()
                .absolute()
                .right(px(3.))
                .w(px(6.))
                .top(px(top * track))
                .h(px((height * track).max(24.)))
                .rounded_full()
                .bg(rgb(SCROLLBAR))
        });

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_scroll_wheel(
                cx.listener(|this, ev: &ScrollWheelEvent, _, cx| this.on_scroll(ev, cx)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| this.on_mouse_down(ev, cx)),
            )
            .on_mouse_move(
                cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.on_mouse_move(ev, cx)),
            )
            .relative()
            .flex_1()
            .h_full()
            .p(px(PAD))
            .flex()
            .flex_col()
            .overflow_hidden()
            .font_family(MONO)
            .text_size(px(FONT_SIZE))
            .text_color(rgb(TEXT))
            .children(lines)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .bottom_0()
                    .w(px(14.))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.scroll_to_y(ev.position.y, cx);
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                        if ev.pressed_button == Some(MouseButton::Left) {
                            cx.stop_propagation();
                            this.scroll_to_y(ev.position.y, cx);
                        }
                    }))
                    .children(thumb),
            )
    }
}
