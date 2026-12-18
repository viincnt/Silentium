//! The grid on screen: one GPUI element that paints every visible cell.
//!
//! - `fit`: measuring a cell and fitting the grid and the PTY to the window
//! - `snapshot`: the emulator's visible cells, grouped into styled runs

mod fit;
mod snapshot;

use gpui::{
    App, BorderStyle, Bounds, Element, ElementId, FontStyle, FontWeight, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Style, TextRun,
    UnderlineStyle, Window, fill, font, outline, point, px, relative, rgb, size,
};

use crate::view::TerminalView;
use snapshot::Run;
use theme::look;

impl TerminalView {
    /// The whole grid as a single element.
    pub(crate) fn grid(&self) -> GridElement {
        let started = std::time::Instant::now();
        let (rows, hollow_cursor) = self.snapshot();
        self.grid_time.set(started.elapsed());
        GridElement {
            rows,
            hollow_cursor,
            look: look(),
            link_spans: self
                .link_hover
                .as_ref()
                .map(|link| link.spans.clone())
                .unwrap_or_default(),
            cell_w: self.cell_w,
            badges: self.hint_badges(),
        }
    }
}

/// A short name drawn over a cell: what a link is called by keyboard.
pub(crate) struct Badge {
    pub row: usize,
    pub col: usize,
    pub text: String,
    /// How many of its letters are typed already.
    pub typed: usize,
}

/// Paints the visible cells directly: one quad per background run and one
/// shaped line per text run, instead of an element per run.
pub(crate) struct GridElement {
    rows: Vec<Vec<Run>>,
    /// (row, column) of the cursor to outline, when the terminal is unfocused.
    hollow_cursor: Option<(usize, usize)>,
    /// What to underline for the link under the mouse: (row, first column,
    /// one past the last column).
    link_spans: Vec<(usize, usize, usize)>,
    cell_w: Pixels,
    look: std::sync::Arc<theme::Look>,
    badges: Vec<Badge>,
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
                px(self.rows.len() as f32 * self.look.line_h).into(),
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
        let line_h = px(self.look.line_h);
        let font_size = px(self.look.font_size);

        // Backgrounds first, so no row's fill can cover a neighbor's glyphs.
        for (y, row) in self.rows.iter().enumerate() {
            let top = bounds.origin.y + line_h * y as f32;
            for run in row.iter().filter(|r| r.bg != self.look.background) {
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
                let mut f = font(self.look.font_family.clone());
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

        for &(row, from, to) in &self.link_spans {
            let origin = point(
                bounds.origin.x + self.cell_w * from as f32,
                bounds.origin.y + line_h * row as f32 + line_h - px(3.),
            );
            let underline = size(self.cell_w * (to - from) as f32, px(1.));
            window.paint_quad(fill(
                Bounds::new(origin, underline),
                rgb(self.look.foreground),
            ));
        }

        for badge in &self.badges {
            let width = self.cell_w * badge.text.chars().count() as f32 + px(6.);
            let origin = point(
                bounds.origin.x + self.cell_w * badge.col as f32 - px(1.),
                bounds.origin.y + line_h * badge.row as f32,
            );
            window.paint_quad(fill(
                Bounds::new(origin, size(width, line_h)),
                rgb(self.look.cursor),
            ));
            // What is typed is dimmed: it only says where the name goes on.
            for (i, c) in badge.text.chars().enumerate() {
                let color = rgb(self.look.background);
                let text_run = TextRun {
                    len: c.len_utf8(),
                    font: {
                        let mut f = font(self.look.font_family.clone());
                        f.weight = FontWeight::BOLD;
                        f
                    },
                    color: if i < badge.typed {
                        gpui::Hsla::from(color).opacity(0.4)
                    } else {
                        color.into()
                    },
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let line = window.text_system().shape_line(
                    SharedString::from(c.to_string()),
                    font_size,
                    &[text_run],
                    Some(self.cell_w),
                );
                let at = point(origin.x + px(3.) + self.cell_w * i as f32, origin.y);
                let _ = line.paint(at, line_h, window, cx);
            }
        }

        if let Some((row, col)) = self.hollow_cursor {
            let origin = point(
                bounds.origin.x + self.cell_w * col as f32,
                bounds.origin.y + line_h * row as f32,
            );
            let cell = Bounds::new(origin, size(self.cell_w, line_h));
            window.paint_quad(outline(cell, rgb(self.look.cursor), BorderStyle::Solid));
        }
    }
}
