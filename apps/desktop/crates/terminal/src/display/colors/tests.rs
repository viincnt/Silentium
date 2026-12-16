use super::*;
use theme::{Metrics, builtin::dark};

fn look() -> Look {
    Look::new(&dark(), &Metrics::default())
}

#[test]
fn indexed_colors() {
    let look = look();
    // The first 16 come from the scheme.
    assert_eq!(indexed(0, &look.ansi), look.ansi[0]);
    assert_eq!(indexed(15, &look.ansi), look.ansi[15]);
    // ANSI black must not match the background, or programs that draw with
    // it (fastfetch's color bar, status lines) show an invisible block.
    assert_ne!(look.ansi[0], look.background);
    assert_ne!(look.ansi[8], look.background);
    // The 6x6x6 cube, and the grayscale ramp after it.
    assert_eq!(indexed(16, &look.ansi), 0x000000);
    assert_eq!(indexed(231, &look.ansi), 0xffffff);
    assert_eq!(indexed(196, &look.ansi), 0xff0000);
    assert_eq!(indexed(232, &look.ansi), 0x080808);
    assert_eq!(indexed(255, &look.ansi), 0xeeeeee);
}

#[test]
fn resolving_colors() {
    let look = look();
    let none = Colors::default();
    assert_eq!(
        resolve(Color::Spec(Rgb { r: 1, g: 2, b: 3 }), &none, &look),
        0x010203
    );
    assert_eq!(resolve(Color::Indexed(1), &none, &look), look.ansi[1]);
    let named = |n| resolve(Color::Named(n), &none, &look);
    assert_eq!(named(NamedColor::Foreground), look.foreground);
    assert_eq!(named(NamedColor::Background), look.background);
    assert_eq!(named(NamedColor::Cursor), look.cursor);
    assert_eq!(named(NamedColor::Red), look.ansi[1]);
    assert_eq!(named(NamedColor::DimRed), look.ansi[1]);

    // What a program sets for itself wins over the scheme.
    let mut colors = Colors::default();
    colors[NamedColor::Foreground] = Some(Rgb {
        r: 0xaa,
        g: 0xbb,
        b: 0xcc,
    });
    assert_eq!(
        resolve(Color::Named(NamedColor::Foreground), &colors, &look),
        0xaabbcc
    );
}
