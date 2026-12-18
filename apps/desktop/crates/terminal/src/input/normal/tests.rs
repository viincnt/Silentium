use alacritty_terminal::vi_mode::ViMotion;

use super::keys::{labels, literal_pattern, motion_of};

#[test]
fn the_keys_of_vi_make_the_motions_of_vi() {
    assert_eq!(motion_of('j'), Some(ViMotion::Down));
    assert_eq!(motion_of('k'), Some(ViMotion::Up));
    assert_eq!(motion_of('w'), Some(ViMotion::SemanticRight));
    assert_eq!(motion_of('W'), Some(ViMotion::WordRight));
    assert_eq!(motion_of('0'), Some(ViMotion::First));
    assert_eq!(motion_of('$'), Some(ViMotion::Last));
    assert_eq!(motion_of('x'), None);
}

#[test]
fn hint_names_are_as_short_as_they_can_be_and_none_starts_another() {
    assert_eq!(labels(0), Vec::<String>::new());
    assert_eq!(labels(3), ["a", "s", "d"]);
    assert_eq!(labels(9).len(), 9);
    assert!(labels(9).iter().all(|l| l.len() == 1));

    let many = labels(10);
    assert!(many.iter().all(|l| l.len() == 2));
    assert_eq!(many[0], "aa");
    assert_eq!(many[9], "sa");
    let mut sorted = many.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 10, "every name is different");
    assert_eq!(labels(81).len(), 81);
    assert_eq!(labels(82)[0].len(), 3);
}

#[test]
fn a_search_is_for_the_text_as_typed_and_ignores_case_unless_there_is_a_capital() {
    assert_eq!(literal_pattern("error"), "(?i)error");
    assert_eq!(literal_pattern("Error"), "Error");
    assert_eq!(literal_pattern("a.b*"), "(?i)a\\.b\\*");
    assert_eq!(literal_pattern("[x]"), "(?i)\\[x\\]");
}

mod emulator {
    use alacritty_terminal::{
        event::{Event, EventListener},
        grid::Dimensions,
        index::{Column, Line, Point},
        selection::SelectionType,
        term::{Config, Term},
        vi_mode::ViMotion,
        vte::ansi::Processor,
    };

    use super::super::ops;

    struct Quiet;
    impl EventListener for Quiet {
        fn send_event(&self, _: Event) {}
    }

    struct Size(usize, usize);
    impl Dimensions for Size {
        fn total_lines(&self) -> usize {
            self.1
        }
        fn screen_lines(&self) -> usize {
            self.1
        }
        fn columns(&self) -> usize {
            self.0
        }
    }

    /// A terminal 20 wide and 5 tall that has been shown `text` and is in
    /// normal mode, with its cursor at the top left of the screen.
    fn shown(text: &str) -> Term<Quiet> {
        let mut term = Term::new(Config::default(), &Size(20, 5), Quiet);
        let mut parser = Processor::<alacritty_terminal::vte::ansi::StdSyncHandler>::new();
        parser.advance(&mut term, text.replace('\n', "\r\n").as_bytes());
        term.toggle_vi_mode();
        ops::go_to(&mut term, true);
        term
    }

    fn lines(n: usize) -> String {
        (1..=n).map(|i| format!("line {i}\n")).collect()
    }

    #[test]
    fn gg_and_g_go_to_the_two_ends_of_the_history() {
        let mut term = shown(&lines(30));
        assert_eq!(term.vi_mode_cursor.point.line, term.topmost_line());
        ops::go_to(&mut term, false);
        assert_eq!(term.vi_mode_cursor.point.line, term.bottommost_line());
        assert_eq!(
            term.grid().display_offset(),
            0,
            "the screen is at the bottom"
        );
        ops::go_to(&mut term, true);
        assert!(
            term.grid().display_offset() > 0,
            "the screen followed to the top"
        );
    }

    #[test]
    fn a_motion_moves_the_cursor_and_a_count_repeats_it() {
        let mut term = shown("one two three\nsecond line\n");
        ops::motion(&mut term, ViMotion::Right, 4);
        assert_eq!(
            term.vi_mode_cursor.point,
            Point::new(term.topmost_line(), Column(4))
        );
        ops::motion(&mut term, ViMotion::Down, 1);
        assert_eq!(term.vi_mode_cursor.point.line, term.topmost_line() + 1);
        ops::motion(&mut term, ViMotion::First, 1);
        assert_eq!(term.vi_mode_cursor.point.column, Column(0));
    }

    #[test]
    fn half_a_page_scrolls_the_screen_and_keeps_the_cursor_on_its_row() {
        let mut term = shown(&lines(30));
        ops::go_to(&mut term, false);
        let row = term.vi_mode_cursor.point.line + term.grid().display_offset();
        ops::scroll_by(&mut term, 2);
        assert_eq!(term.grid().display_offset(), 2);
        assert_eq!(
            term.vi_mode_cursor.point.line + term.grid().display_offset(),
            row
        );
        ops::scroll_by(&mut term, -2);
        assert_eq!(term.grid().display_offset(), 0);
    }

    #[test]
    fn a_search_finds_the_match_in_the_history_and_n_goes_on_to_the_next() {
        let mut term = shown(&lines(30));
        ops::go_to(&mut term, false);
        assert!(
            ops::find(&mut term, "line 12", false, true),
            "backward from the bottom"
        );
        assert_eq!(term.selection_to_string().as_deref(), Some("line 12"));

        // The next one up is a different line.
        assert!(ops::find(&mut term, "line 1", false, true));
        assert_ne!(term.selection_to_string().as_deref(), Some("line 12"));

        assert!(!ops::find(&mut term, "no such text", true, true));
    }

    #[test]
    fn searching_ignores_case_until_a_capital_is_typed() {
        let mut term = shown("Hello World\n");
        assert!(ops::find(&mut term, "world", true, true));
        assert_eq!(term.selection_to_string().as_deref(), Some("World"));
        ops::go_to(&mut term, true);
        assert!(!ops::find(&mut term, "WORLD", true, true));
    }

    #[test]
    fn visual_mode_selects_from_where_it_started_to_where_the_cursor_goes() {
        let mut term = shown("alpha beta\n");
        let on = ops::select(&mut term, SelectionType::Simple, None);
        assert_eq!(on, Some(SelectionType::Simple));
        ops::motion(&mut term, ViMotion::Right, 4);
        assert_eq!(term.selection_to_string().as_deref(), Some("alpha"));

        // The same key again stops selecting.
        assert_eq!(ops::select(&mut term, SelectionType::Simple, on), None);
        assert!(term.selection.is_none());
    }

    #[test]
    fn a_line_selection_takes_the_whole_line() {
        let mut term = shown("first line\nsecond line\n");
        ops::motion(&mut term, ViMotion::Down, 1);
        ops::select(&mut term, SelectionType::Lines, None);
        let text = term.selection_to_string().unwrap();
        assert!(text.starts_with("second line"), "{text:?}");
        let _ = Line(0);
    }
}
