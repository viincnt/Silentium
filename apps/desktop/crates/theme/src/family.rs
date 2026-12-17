//! Schemes grouped the way the settings show them: a family (`Catppuccin`)
//! with a flavor for each of its schemes (`Mocha`, `Latte`).
//!
//! The classic and built-in schemes are grouped by their names (see
//! [`classic::family_and_flavor`]); a theme the user saved is a family of its
//! own, with one flavor.

use super::{
    builtin,
    classic::family_and_flavor,
    scheme::{Kind, Scheme},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Flavor {
    /// `Mocha`, or the family's own name when it has only one.
    pub label: String,
    pub scheme: Scheme,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Family {
    pub name: String,
    pub flavors: Vec<Flavor>,
}

impl Family {
    /// The flavors made for a window of `kind`.
    pub fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &Flavor> {
        self.flavors.iter().filter(move |f| f.scheme.kind == kind)
    }

    pub fn has_kind(&self, kind: Kind) -> bool {
        self.of_kind(kind).next().is_some()
    }

    /// Whether `name` is the name of one of its schemes.
    pub fn contains(&self, name: &str) -> bool {
        self.flavors.iter().any(|f| f.scheme.name == name)
    }
}

/// Groups `schemes`, keeping their order: a family sits where its first
/// scheme was.
pub fn families(schemes: &[Scheme]) -> Vec<Family> {
    let mut out: Vec<Family> = Vec::new();
    for scheme in schemes {
        let (name, label) = if builtin::is_builtin(&scheme.name) {
            let (family, flavor) = family_and_flavor(&scheme.name);
            (family.to_owned(), flavor.to_owned())
        } else {
            (scheme.name.clone(), scheme.name.clone())
        };
        let flavor = Flavor {
            label,
            scheme: scheme.clone(),
        };
        match out.iter_mut().find(|f| f.name == name) {
            Some(family) => family.flavors.push(flavor),
            None => out.push(Family {
                name,
                flavors: vec![flavor],
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests;
