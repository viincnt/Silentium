use super::*;

#[test]
fn the_default_keeps_five_thousand_lines() {
    assert_eq!(Terminal::default().scrollback, 5_000);
}

#[test]
fn the_steps_go_to_the_neighbors_and_stop_at_the_ends() {
    let at = |scrollback| Terminal { scrollback };
    assert_eq!(at(5_000).less_scrollback(), Some(2_000));
    assert_eq!(at(5_000).more_scrollback(), Some(10_000));
    assert_eq!(at(0).less_scrollback(), None);
    assert_eq!(at(100_000).more_scrollback(), None);
    // A value typed in the file, between two steps, goes to the nearest ones.
    assert_eq!(at(3_000).less_scrollback(), Some(2_000));
    assert_eq!(at(3_000).more_scrollback(), Some(5_000));
}

#[test]
fn clamp_caps_a_value_typed_by_hand() {
    let mut terminal = Terminal {
        scrollback: 10_000_000,
    };
    terminal.clamp();
    assert_eq!(terminal.scrollback, 100_000);
}
