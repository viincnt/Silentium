use super::*;

#[test]
fn every_classic_is_readable_and_has_a_credit() {
    let all = all();
    assert_eq!(all.len(), 13);
    for Classic { scheme, credit } in &all {
        let (bg, fg) = (scheme.background.0, scheme.foreground.0);
        assert_ne!(bg, fg, "{}", scheme.name);
        // Programs draw with ANSI black and white: neither may vanish into
        // the background.
        assert_ne!(scheme.ansi[0].0, bg, "{} black", scheme.name);
        assert_ne!(scheme.ansi[7].0, bg, "{} white", scheme.name);
        assert_ne!(scheme.ansi[8].0, bg, "{} bright black", scheme.name);
        assert!(!credit.author.is_empty() && credit.url.starts_with("https://"));
        // A dark scheme has a dark background, and the other way round.
        let luma = |c: u32| ((c >> 16) & 0xff) * 299 + ((c >> 8) & 0xff) * 587 + (c & 0xff) * 114;
        match scheme.kind {
            Kind::Dark => assert!(luma(bg) < luma(fg), "{}", scheme.name),
            Kind::Light => assert!(luma(bg) > luma(fg), "{}", scheme.name),
        }
        // What the file format keeps is what was written.
        assert_eq!(Scheme::from_toml(&scheme.to_toml()).unwrap(), *scheme);
    }
    let mut names: Vec<_> = all.iter().map(|c| c.scheme.name.clone()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), all.len(), "names are unique");
}

#[test]
fn every_credited_project_is_listed_once() {
    for Classic { credit, .. } in all() {
        assert_eq!(CREDITS.iter().filter(|c| **c == credit).count(), 1);
    }
}

#[test]
fn a_scheme_is_found_in_its_family_by_name() {
    assert_eq!(
        family_and_flavor("Catppuccin Mocha"),
        ("Catppuccin", "Mocha")
    );
    assert_eq!(
        family_and_flavor("Catppuccin Frappé"),
        ("Catppuccin", "Frappé")
    );
    assert_eq!(family_and_flavor("Solarized Light"), ("Solarized", "Light"));
    assert_eq!(family_and_flavor("Silentium Dark"), ("Silentium", "Dark"));
    assert_eq!(family_and_flavor("One Dark"), ("One", "Dark"));
    // Alone in its family, a scheme is its own flavor.
    assert_eq!(family_and_flavor("Dracula"), ("Dracula", "Dracula"));
    assert_eq!(
        family_and_flavor("Tokyo Night"),
        ("Tokyo Night", "Tokyo Night")
    );
    // A name that only starts like a family's is not in it.
    assert_eq!(family_and_flavor("Onerous"), ("Onerous", "Onerous"));
}
