//! The grid on screen: fitting it to the window, and turning the emulator's
//! cells into rows of styled text.

use alacritty_terminal::{grid::Dimensions, term::cell::Flags, vte::ansi::CursorShape};
use gpui::{
    App, BorderStyle, Bounds, Element, ElementId, FontStyle, FontWeight, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Style, TextRun,
    UnderlineStyle, Window, fill, font, outline, point, px, relative, rgb, size,
};

use crate::terminal::view::TerminalView;
use crate::theme::{self, BG, FONT_SIZE, LINE_H, MONO, PAD, SELECTION, TEXT, TITLEBAR_H};

/// A run of cells in one row that share the same style.
struct Run {
    /// First column of the run.
    col: usize,
    /// Columns the run covers (a wide character covers two).
    cols: usize,
    /// A wide character gets a run of its own: glyphs are snapped to the cell
    /// grid by index, which only matches columns when every glyph is one cell.
    wide: bool,
    text: String,
    fg: u32,
    bg: u32,
    bold: bool,
    italic: bool,
    underline: bool,
}

impl TerminalView {
    /// Measures one cell and fits the grid (and the PTY) to the window.
    pub(in crate::terminal) fn fit_to_window(&mut self, window: &Window) {
        let text_system = window.text_system();
        let font_id = text_system.resolve_font(&font(MONO));
        self.cell_w = text_system
            .advance(font_id, px(FONT_SIZE), 'm')
            .map(|s| s.width)
            .unwrap_or(px(8.4));

        let view = window.viewport_size();
        self.view_h = f32::from(view.height) - TITLEBAR_H;
        let cols = ((view.width - px(2. * PAD)) / self.cell_w).floor() as usize;
        let rows = ((view.height - px(TITLEBAR_H + 2. * PAD)) / px(LINE_H)).floor() as usize;
        self.session
            .resize(cols, rows, f32::from(self.cell_w) as u16, LINE_H as u16);
    }

    /// The whole grid as a single element.
    pub(in crate::terminal) fn grid(&self) -> GridElement {
        let (rows, hollow_cursor) = self.snapshot();
        GridElement {
            rows,
            hollow_cursor,
            cell_w: self.cell_w,
        }
    }

    /// Groups the visible cells into styled runs, row by row.
    ///
    /// Also returns where to outline the cursor when the terminal is not
    /// focused: then it is a hollow box instead of an inverted cell.
    fn snapshot(&self) -> (Vec<Vec<Run>>, Option<(usize, usize)>) {
        let term = self.session.term.lock();
        let content = term.renderable_content();
        let offset = content.display_offset as i32;
        let cursor = content.cursor;
        let mut hollow_cursor = None;
        let mut grid: Vec<Vec<Run>> = (0..term.screen_lines()).map(|_| Vec::new()).collect();
        // Text still being composed (a dead key's accent) is drawn at the cursor.
        let marked: Vec<char> = self.marked.as_deref().unwrap_or_default().chars().collect();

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
            let on_cursor =
                self.cursor_on && cell.point == cursor.point && cursor.shape != CursorShape::Hidden;
            if on_cursor && self.focused {
                std::mem::swap(&mut fg, &mut bg);
            } else if on_cursor {
                hollow_cursor = Some(((cell.point.line.0 + offset) as usize, cell.point.column.0));
            }
            if content.selection.is_some_and(|s| s.contains(cell.point)) {
                bg = SELECTION;
            }
            let mut ch = if cell.flags.contains(Flags::HIDDEN) {
                ' '
            } else {
                cell.c
            };
            let bold = cell.flags.contains(Flags::BOLD);
            let italic = cell.flags.contains(Flags::ITALIC);
            let mut underline = cell.flags.intersects(Flags::ALL_UNDERLINES);

            if cell.point.line == cursor.point.line
                && cell.point.column >= cursor.point.column
                && let Some(&composing) = marked.get(cell.point.column.0 - cursor.point.column.0)
            {
                (ch, fg, bg, underline) = (composing, TEXT, BG, true);
            }

            let wide = cell.flags.contains(Flags::WIDE_CHAR);
            let width = if wide { 2 } else { 1 };
            match row.last_mut() {
                Some(r)
                    if !wide
                        && !r.wide
                        && (r.fg, r.bg, r.bold, r.italic, r.underline)
                            == (fg, bg, bold, italic, underline) =>
                {
                    r.text.push(ch);
                    r.cols += width;
                }
                _ => row.push(Run {
                    col: cell.point.column.0,
                    cols: width,
                    wide,
                    text: ch.to_string(),
                    fg,
                    bg,
                    bold,
                    italic,
                    underline,
                }),
            }
        }
        (grid, hollow_cursor)
    }
}

/// Paints the visible cells directly: one quad per background run and one
/// shaped line per text run, instead of an element per run.
pub(in crate::terminal) struct GridElement {
    rows: Vec<Vec<Run>>,
    /// (row, column) of the cursor to outline, when the terminal is unfocused.
    hollow_cursor: Option<(usize, usize)>,
    cell_w: Pixels,
}

impl IntoElement for GridElement {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for GridElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style {
            size: size(
                relative(1.).into(),
                px(self.rows.len() as f32 * LINE_H).into(),
            ),
            flex_shrink: 0.,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let line_h = px(LINE_H);
        let font_size = px(FONT_SIZE);

        // Backgrounds first, so no row's fill can cover a neighbor's glyphs.
        for (y, row) in self.rows.iter().enumerate() {
            let top = bounds.origin.y + line_h * y as f32;
            for run in row.iter().filter(|r| r.bg != BG) {
                let origin = point(bounds.origin.x + self.cell_w * run.col as f32, top);
                let run_size = size(self.cell_w * run.cols as f32, line_h);
                window.paint_quad(fill(Bounds::new(origin, run_size), rgb(run.bg)));
            }
        }

        for (y, row) in self.rows.iter().enumerate() {
            let top = bounds.origin.y + line_h * y as f32;
            for run in row {
                if !run.underline && run.text.chars().all(|c| c == ' ') {
                    continue;
                }
                let mut f = font(MONO);
                if run.bold {
                    f.weight = FontWeight::BOLD;
                }
                if run.italic {
                    f.style = FontStyle::Italic;
                }
                let color = rgb(run.fg).into();
                let text_run = TextRun {
                    len: run.text.len(),
                    font: f,
                    color,
                    background_color: None,
                    underline: run.underline.then(|| UnderlineStyle {
                        thickness: px(1.),
                        color: Some(color),
                        wavy: false,
                    }),
                    strikethrough: None,
                };
                let line = window.text_system().shape_line(
                    SharedString::from(run.text.clone()),
                    font_size,
                    &[text_run],
                    // Snap glyphs to the cell grid, so a fallback font's
                    // advance cannot push a row out of line.
                    Some(self.cell_w),
                );
                let origin = point(bounds.origin.x + self.cell_w * run.col as f32, top);
                let _ = line.paint(origin, line_h, window, cx);
            }
        }

        if let Some((row, col)) = self.hollow_cursor {
            let origin = point(
                bounds.origin.x + self.cell_w * col as f32,
                bounds.origin.y + line_h * row as f32,
            );
            let cell = Bounds::new(origin, size(self.cell_w, line_h));
            window.paint_quad(outline(cell, rgb(TEXT), BorderStyle::Solid));
        }
    }
}
