use super::*;

#[test]
fn flavors_are_grouped_by_family_and_split_by_kind() {
    let all = builtin::all();
    let families = families(&all);
    let find = |name: &str| families.iter().find(|f| f.name == name).unwrap();

    let catppuccin = find("Catppuccin");
    let dark: Vec<_> = catppuccin
        .of_kind(Kind::Dark)
        .map(|f| f.label.as_str())
        .collect();
    assert_eq!(dark, ["Mocha", "Macchiato", "Frappé"]);
    let light: Vec<_> = catppuccin
        .of_kind(Kind::Light)
        .map(|f| f.label.as_str())
        .collect();
    assert_eq!(light, ["Latte"]);

    // Both kinds, one flavor each.
    assert!(find("Solarized").has_kind(Kind::Dark) && find("Solarized").has_kind(Kind::Light));
    assert!(find("Silentium").contains("Silentium Light"));
    // Alone in its family.
    assert_eq!(find("Dracula").flavors.len(), 1);
    // Every scheme is in exactly one family: 15 schemes, 8 families.
    let total: usize = families.iter().map(|f| f.flavors.len()).sum();
    assert_eq!(total, all.len());
    assert_eq!(families.len(), 8);
}

#[test]
fn a_saved_theme_is_a_family_of_its_own_even_when_named_like_one() {
    let mut mine = builtin::dark();
    mine.name = "Catppuccin Mine".into();
    let mut schemes = builtin::all();
    schemes.push(mine);
    let families = families(&schemes);
    let catppuccin = families.iter().find(|f| f.name == "Catppuccin").unwrap();
    assert!(!catppuccin.contains("Catppuccin Mine"));
    assert!(families.iter().any(|f| f.name == "Catppuccin Mine"));
}
