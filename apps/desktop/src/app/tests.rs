use super::{active_after_close, active_after_move};

#[test]
fn closing_a_tab_keeps_the_same_tab_active_or_picks_a_neighbor() {
    // Before the active tab: it shifts left. After it: nothing changes.
    assert_eq!(active_after_close(3, 1, 4), 2);
    assert_eq!(active_after_close(1, 3, 4), 1);
    // The active tab itself: its neighbor, or the new last one.
    assert_eq!(active_after_close(1, 1, 4), 1);
    assert_eq!(active_after_close(3, 3, 3), 2);
}

#[test]
fn moving_a_tab_keeps_the_same_tab_active() {
    // The moved tab was the active one: it goes where it was dropped.
    assert_eq!(active_after_move(1, 1, 3), 3);
    // It crossed the active one: that one shifts by a place.
    assert_eq!(active_after_move(2, 0, 3), 1);
    assert_eq!(active_after_move(1, 3, 0), 2);
    // It stayed on one side: nothing changes.
    assert_eq!(active_after_move(3, 0, 1), 3);
    assert_eq!(active_after_move(0, 2, 3), 0);
}
