use super::*;
use crate::settings::appearance::Mode;

#[test]
fn the_ui_follows_the_scheme_and_the_row_height_follows_the_font() {
    // The default is the dark built-in scheme.
    let ui = Look::new(&Appearance::default(), true).ui;
    assert_eq!((ui.bg, ui.text, ui.accent), (0x1e2024, 0xd8dadf, 0x8fb573));
    // Surfaces move from the background toward the text, a step at a time.
    assert!(ui.bg < ui.card && ui.card < ui.border && ui.border < ui.hover);

    let mut appearance = Appearance {
        mode: Mode::Light,
        ..Appearance::default()
    };
    appearance.font.size = 20.0;
    appearance.font.line_height = 1.5;
    let look = Look::new(&appearance, true);
    assert_eq!(look.ui.bg, 0xf6f6f4);
    // On a light scheme they move toward the dark text: the card is darker.
    assert!(look.ui.card < look.ui.bg);
    assert_eq!(look.line_h, 30.0);
    assert!(!look.translucent());
    appearance.window.opacity = 0.9;
    assert!(Look::new(&appearance, true).translucent());
}
