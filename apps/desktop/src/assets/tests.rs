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

/// Every Devicon logo loads from its path and leaves visible pixels when
/// drawn the way GPUI does: only its alpha counts, so a logo must not lean on
/// a second color to show its shape.
#[test]
fn devicons_load_and_render() {
    for (name, _) in devicons::DEVICONS {
        let path = format!("{}{name}.svg", devicons::PREFIX);
        let bytes = Assets
            .load(&path)
            .unwrap()
            .unwrap_or_else(|| panic!("missing {path}"));
        let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut pixmap = resvg::tiny_skia::Pixmap::new(64, 64).unwrap();
        let scale = 64. / tree.size().width().max(tree.size().height());
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let visible = pixmap.pixels().iter().filter(|p| p.alpha() > 0).count();
        assert!(visible > 64, "{name} draws almost nothing ({visible} px)");
        assert!(visible < 64 * 64 * 95 / 100, "{name} is a solid block");
        assert!(
            Assets
                .list(devicons::PREFIX)
                .unwrap()
                .iter()
                .any(|p| *p == path),
            "{path} not listed"
        );
    }
    assert!(Assets.load("devicon/nope.svg").unwrap().is_none());
}
