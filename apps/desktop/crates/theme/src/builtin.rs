//! The schemes that come with the app: the two of its own, one per kind of
//! window, and the classic ones (see [`classic`]).

use super::{
    classic::{self, Credit},
    scheme::{Hex, Kind, Scheme},
};

fn hex<const N: usize>(colors: [u32; N]) -> [Hex; N] {
    colors.map(Hex)
}

/// The graphite scheme the app has always had. ANSI black must not match the
/// background, or programs that draw with it (fastfetch's color bar, status
/// lines) show an invisible block.
pub fn dark() -> Scheme {
    Scheme {
        name: "Silentium Dark".into(),
        kind: Kind::Dark,
        background: Hex(0x1e2024),
        foreground: Hex(0xd8dadf),
        cursor: Hex(0xd8dadf),
        selection: Hex(0x3d4450),
        ansi: hex([
            0x000000, 0xe0575b, 0x8fb573, 0xe5c07b, 0x61afef, 0xc678dd, 0x56b6c2, 0xd8dadf,
            0x5c6370, 0xf06e72, 0xa5cc89, 0xf0d28f, 0x7ec0f5, 0xd78ae8, 0x6fcbd6, 0xffffff,
        ]),
    }
}

/// Its light counterpart: silver paper, with the colors darkened to stay
/// readable on it.
pub fn light() -> Scheme {
    Scheme {
        name: "Silentium Light".into(),
        kind: Kind::Light,
        background: Hex(0xf6f6f4),
        foreground: Hex(0x24262a),
        cursor: Hex(0x24262a),
        selection: Hex(0xd5dae2),
        ansi: hex([
            0x24262a, 0xc2383d, 0x4d7a2e, 0x9a6f0c, 0x2a63b8, 0x9b3fb8, 0x1f7f8c, 0x6b6f78,
            0x5c6370, 0xd8484d, 0x5f922f, 0xb5851a, 0x3a78d6, 0xb454d4, 0x2c9aa8, 0x8b8f98,
        ]),
    }
}

pub fn all() -> Vec<Scheme> {
    let mut all = vec![dark(), light()];
    all.extend(classic::all().into_iter().map(|c| c.scheme));
    all
}

/// Who made the scheme called `name`, when it is a classic one.
pub fn credit(name: &str) -> Option<Credit> {
    classic::all()
        .into_iter()
        .find(|c| c.scheme.name == name)
        .map(|c| c.credit)
}

/// Whether `name` belongs to a scheme that cannot be replaced.
pub fn is_builtin(name: &str) -> bool {
    all().iter().any(|scheme| scheme.name == name)
}
