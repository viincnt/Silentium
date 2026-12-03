use super::active_after_close;

#[test]
fn closing_before_the_active_tab_shifts_it_left() {
    assert_eq!(active_after_close(3, 1, 4), 2);
}

#[test]
fn closing_after_the_active_tab_keeps_it() {
    assert_eq!(active_after_close(1, 3, 4), 1);
}

#[test]
fn closing_the_active_tab_selects_its_neighbor() {
    assert_eq!(active_after_close(1, 1, 4), 1);
}

#[test]
fn closing_the_last_active_tab_selects_the_new_last() {
    assert_eq!(active_after_close(3, 3, 3), 2);
}
