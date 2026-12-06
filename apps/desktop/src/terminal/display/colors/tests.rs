use super::*;

#[test]
fn indexed_colors() {
    assert_eq!(indexed(0), ANSI[0]);
    assert_eq!(indexed(15), ANSI[15]);

    assert_ne!(ANSI[0], BG);
    assert_ne!(ANSI[8], BG);

    assert_eq!(indexed(16), 0x000000);
    assert_eq!(indexed(231), 0xffffff);
    assert_eq!(indexed(196), 0xff0000); // pure red in the 6x6x6 cube

    assert_eq!(indexed(232), 0x080808);
    assert_eq!(indexed(255), 0xeeeeee);
}

#[test]
fn resolving_colors() {
    let none = Colors::default();
    assert_eq!(
        resolve(Color::Spec(Rgb { r: 1, g: 2, b: 3 }), &none),
        0x010203
    );
    assert_eq!(resolve(Color::Indexed(1), &none), ANSI[1]);
    assert_eq!(resolve(Color::Named(NamedColor::Foreground), &none), TEXT);
    assert_eq!(resolve(Color::Named(NamedColor::Background), &none), BG);
    assert_eq!(resolve(Color::Named(NamedColor::Red), &none), ANSI[1]);
    assert_eq!(resolve(Color::Named(NamedColor::DimRed), &none), ANSI[1]);

    let mut colors = Colors::default();
    colors[NamedColor::Foreground] = Some(Rgb {
        r: 0xaa,
        g: 0xbb,
        b: 0xcc,
    });
    assert_eq!(
        resolve(Color::Named(NamedColor::Foreground), &colors),
        0xaabbcc
    );
}
