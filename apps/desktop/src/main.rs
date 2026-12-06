mod app;
mod assets;
mod i18n;
mod popup;
mod terminal;
mod theme;
mod titlebar;
mod ui;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, point, px, size,
};

use app::{CloseTab, NewTab, NextTab, PrevTab, Silentium};
use assets::Assets;

fn main() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        theme::load_fonts(cx);
        cx.bind_keys([
            KeyBinding::new("cmd-t", NewTab, None),
            KeyBinding::new("cmd-w", CloseTab, None),
            KeyBinding::new("ctrl-tab", NextTab, None),
            KeyBinding::new("ctrl-shift-tab", PrevTab, None),
            KeyBinding::new("cmd-shift-]", NextTab, None),
            KeyBinding::new("cmd-shift-[", PrevTab, None),
        ]);
        let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Silentium".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(14.), px(14.))),
                }),
                window_background: WindowBackgroundAppearance::Opaque,
                // On macOS the title bar moves the window itself; see `titlebar::window_drag`.
                is_movable: !cfg!(target_os = "macos"),
                ..Default::default()
            },
            |_, cx| cx.new(Silentium::new),
        )
        .unwrap();
        cx.activate(true);
    });
}
