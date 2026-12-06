use super::*;
use lucide_static_svg::Icon;

/// Every icon the app draws.
const USED: [Icon; 20] = [
    Icon::BookOpen,
    Icon::Check,
    Icon::ChevronDown,
    Icon::ChevronUp,
    Icon::ChevronsUpDown,
    Icon::CircleArrowUp,
    Icon::FileText,
    Icon::Info,
    Icon::Menu,
    Icon::Minus,
    Icon::Monitor,
    Icon::Moon,
    Icon::Palette,
    Icon::Plus,
    Icon::RotateCcw,
    Icon::Search,
    Icon::Settings,
    Icon::SquareTerminal,
    Icon::Sun,
    Icon::X,
];

#[test]
fn bundled_icons_load() {
    for icon in USED {
        let path = icon.asset_path();
        let data = Assets.load(path).unwrap();
        assert!(data.is_some(), "missing {path}");
    }
    assert!(Assets.load("icons/nope.svg").unwrap().is_none());
}

/// Renders the way GPUI does (usvg + resvg, keeping only the alpha channel)
/// and checks that every icon leaves visible pixels.
#[test]
fn icons_render_to_visible_pixels() {
    for icon in USED {
        let name = icon.name();
        let bytes = Assets.load(icon.asset_path()).unwrap().unwrap();
        let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let size = tree.size();
        let mut pixmap =
            resvg::tiny_skia::Pixmap::new(size.width() as u32 * 2, size.height() as u32 * 2)
                .unwrap();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(2.0, 2.0),
            &mut pixmap.as_mut(),
        );
        let visible = pixmap.pixels().iter().filter(|p| p.alpha() > 0).count();
        eprintln!("{name}: {visible} visible pixels");
        assert!(visible > 0, "{name} rendered fully transparent");
    }
}
