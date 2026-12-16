use super::*;

#[test]
fn the_mode_picks_the_scheme() {
    let mut appearance = Appearance {
        mode: Mode::System,
        ..Appearance::default()
    };
    assert_eq!(appearance.scheme(true).kind, Kind::Dark);
    assert_eq!(appearance.scheme(false).kind, Kind::Light);
    appearance.mode = Mode::Light;
    assert_eq!(appearance.scheme(true).kind, Kind::Light);
    appearance.mode = Mode::Dark;
    assert_eq!(appearance.scheme(false).kind, Kind::Dark);
}

#[test]
fn values_a_file_got_wrong_are_brought_back_in_range() {
    let mut appearance = Appearance::default();
    appearance.font.size = 400.0;
    appearance.font.line_height = 0.1;
    appearance.window.opacity = 0.0;
    appearance.window.padding = -5.0;
    appearance.font.family = "  ".into();
    appearance.dark.kind = Kind::Light;
    appearance.clamp();
    assert_eq!(appearance.font.size, FONT_SIZE.1);
    assert_eq!(appearance.font.line_height, LINE_HEIGHT.0);
    assert_eq!(appearance.window.opacity, OPACITY.0);
    assert_eq!(appearance.window.padding, PADDING.0);
    assert_eq!(appearance.font.family, "OpenMono Nerd");
    assert_eq!(appearance.dark.kind, Kind::Dark);
}
