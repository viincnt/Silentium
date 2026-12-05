use super::*;

const SGR: TermMode = TermMode::SGR_MOUSE;

#[test]
fn sgr_press_and_release_use_the_same_button() {
    assert_eq!(encode(SGR, 0, 4, 9, false), Some(b"\x1b[<0;5;10M".to_vec()));
    assert_eq!(encode(SGR, 0, 4, 9, true), Some(b"\x1b[<0;5;10m".to_vec()));
    assert_eq!(encode(SGR, 2, 0, 0, false), Some(b"\x1b[<2;1;1M".to_vec()));
}

#[test]
fn sgr_has_no_coordinate_limit() {
    assert_eq!(
        encode(SGR, 0, 299, 399, false),
        Some(b"\x1b[<0;300;400M".to_vec())
    );
}

#[test]
fn sgr_wheel_and_motion_codes() {
    assert_eq!(
        encode(SGR, WHEEL_UP, 0, 0, false),
        Some(b"\x1b[<64;1;1M".to_vec())
    );
    assert_eq!(
        encode(SGR, WHEEL_DOWN, 0, 0, false),
        Some(b"\x1b[<65;1;1M".to_vec())
    );
    assert_eq!(
        encode(SGR, MOTION | NO_BUTTON, 1, 1, false),
        Some(b"\x1b[<35;2;2M".to_vec())
    );
}

#[test]
fn modifiers_add_bits() {
    assert_eq!(modifier_bits(true, false), 8);
    assert_eq!(modifier_bits(false, true), 16);
    assert_eq!(modifier_bits(true, true), 24);
}

#[test]
fn legacy_encoding_offsets_everything_by_32() {
    let none = TermMode::empty();
    assert_eq!(
        encode(none, 0, 0, 0, false),
        Some(vec![0x1b, b'[', b'M', 32, 33, 33])
    );
    // A release loses the button: it is reported as 3.
    assert_eq!(
        encode(none, 2, 0, 0, true),
        Some(vec![0x1b, b'[', b'M', 35, 33, 33])
    );
}

#[test]
fn legacy_encoding_drops_what_does_not_fit_in_a_byte() {
    assert!(encode(TermMode::empty(), 0, 222, 0, false).is_some());
    assert_eq!(encode(TermMode::empty(), 0, 223, 0, false), None);
}

#[test]
fn utf8_encoding_reaches_further() {
    let utf8 = TermMode::UTF8_MOUSE;
    let bytes = encode(utf8, 0, 300, 0, false).unwrap();
    assert_eq!(&bytes[..3], b"\x1b[M");
    assert_eq!(
        std::str::from_utf8(&bytes[3..]).unwrap().chars().nth(1),
        Some('\u{14d}')
    );
    assert_eq!(encode(utf8, 0, 2100, 0, false), None);
}

#[test]
fn which_motion_is_wanted() {
    assert!(!wants_motion(TermMode::MOUSE_REPORT_CLICK, true));
    assert!(wants_motion(TermMode::MOUSE_DRAG, true));
    assert!(!wants_motion(TermMode::MOUSE_DRAG, false));
    assert!(wants_motion(TermMode::MOUSE_MOTION, false));
}
