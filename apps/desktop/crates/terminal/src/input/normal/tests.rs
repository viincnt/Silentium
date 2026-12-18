use super::keys::{labels, literal_pattern};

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

mod keymap {
    use super::super::{
        commands::{Cmd, NORMAL_COMMANDS},
        keymap::{Keymap, Lookup, parse_sequence, sequence_caps, sequences_clash, token},
        keys::Press,
    };

    fn defaults() -> Keymap {
        Keymap::new(|_| None)
    }

    fn typed(text: &str) -> Vec<String> {
        parse_sequence(text)
    }

    #[test]
    fn a_sequence_is_split_into_characters_and_named_keys() {
        assert_eq!(parse_sequence("gg"), ["g", "g"]);
        assert_eq!(parse_sequence("<c-d>"), ["<c-d>"]);
        assert_eq!(parse_sequence("g<esc>x"), ["g", "<esc>", "x"]);
        assert_eq!(parse_sequence("<"), ["<"]);
        assert_eq!(parse_sequence("<>"), ["<", ">"]);
        assert_eq!(parse_sequence("a<b"), ["a", "<", "b"]);
    }

    #[test]
    fn keys_make_tokens_the_same_way_a_sequence_spells_them() {
        assert_eq!(token(&Press::Char('G')).as_deref(), Some("G"));
        assert_eq!(token(&Press::Char(' ')).as_deref(), Some("<space>"));
        assert_eq!(token(&Press::Ctrl('d')).as_deref(), Some("<c-d>"));
        assert_eq!(
            token(&Press::Named("escape".into())).as_deref(),
            Some("<esc>")
        );
        assert_eq!(token(&Press::Named("f1".into())).as_deref(), Some("<f1>"));
        assert_eq!(
            token(&Press::Named("pagedown".into())).as_deref(),
            Some("<pagedown>")
        );
        assert_eq!(token(&Press::Named("shift".into())), None);
    }

    #[test]
    fn the_defaults_run_what_they_say() {
        let map = defaults();
        assert_eq!(map.lookup(&typed("j"), false), Lookup::Run(Cmd::Down));
        assert_eq!(map.lookup(&typed("<down>"), false), Lookup::Run(Cmd::Down));
        assert_eq!(
            map.lookup(&typed("<c-d>"), false),
            Lookup::Run(Cmd::HalfDown)
        );
        assert_eq!(map.lookup(&typed("g"), false), Lookup::Pending);
        assert_eq!(map.lookup(&typed("gg"), false), Lookup::Run(Cmd::Top));
        assert_eq!(map.lookup(&typed("gx"), false), Lookup::Nothing);
        assert_eq!(map.lookup(&typed("yf"), false), Lookup::Run(Cmd::HintsCopy));
        assert_eq!(map.lookup(&typed("q"), false), Lookup::Nothing);
    }

    #[test]
    fn y_copies_the_selection_while_selecting_and_starts_yy_otherwise() {
        let map = defaults();
        assert_eq!(map.lookup(&typed("y"), true), Lookup::Run(Cmd::Yank));
        assert_eq!(map.lookup(&typed("y"), false), Lookup::Pending);
        assert_eq!(map.lookup(&typed("yy"), false), Lookup::Run(Cmd::YankLine));
    }

    #[test]
    fn what_the_user_changed_replaces_the_defaults_of_that_command_only() {
        let map = Keymap::new(|id| (id == "down").then(|| vec!["x".to_owned()]));
        assert_eq!(map.lookup(&typed("x"), false), Lookup::Run(Cmd::Down));
        assert_eq!(map.lookup(&typed("j"), false), Lookup::Nothing);
        assert_eq!(map.lookup(&typed("k"), false), Lookup::Run(Cmd::Up));
        assert_eq!(map.sequences_of(Cmd::Down), ["x"]);
        assert_eq!(map.sequences_of(Cmd::HalfDown), ["d", "<c-d>"]);
    }

    #[test]
    fn no_default_hides_another_and_every_command_has_a_key() {
        let mut seen: Vec<(&str, &str)> = Vec::new();
        for command in &NORMAL_COMMANDS {
            assert!(!command.defaults.is_empty(), "{} has no key", command.id);
            for key in command.defaults {
                for (other_id, other) in &seen {
                    let other_command = NORMAL_COMMANDS.iter().find(|c| c.id == *other_id).unwrap();
                    assert!(
                        !command.clashes(key, other_command, other),
                        "{} ({key}) clashes with {other_id} ({other})",
                        command.id
                    );
                }
                seen.push((command.id, key));
            }
        }
        let mut ids: Vec<_> = NORMAL_COMMANDS.iter().map(|c| c.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), NORMAL_COMMANDS.len(), "ids are unique");
    }

    #[test]
    fn two_sequences_clash_when_one_starts_the_other() {
        assert!(sequences_clash("g", "gg"));
        assert!(sequences_clash("gg", "gg"));
        assert!(!sequences_clash("gg", "gh"));
        assert!(!sequences_clash("<c-d>", "d"));
    }

    #[test]
    fn caps_show_each_key_of_a_sequence() {
        assert_eq!(sequence_caps("gg"), ["g", "g"]);
        assert_eq!(sequence_caps("<c-d>"), ["\u{2303}", "D"]);
        assert_eq!(sequence_caps("<esc>"), ["\u{238b}"]);
    }
}
