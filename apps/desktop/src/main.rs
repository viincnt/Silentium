mod app;
mod assets;
mod i18n;
mod popup;
mod settings;
mod terminal;
mod theme;
mod titlebar;
mod ui;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions,
    point, px, size,
};

use app::{CloseTab, NewTab, NextTab, PrevTab, Silentium};
use assets::Assets;
use settings::Settings;
use theme::{Look, set_look};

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
        let settings = Settings::load();
        let system_dark = app::is_dark_appearance(cx.window_appearance());
        let look = Look::new(&settings.appearance, system_dark);
        let background = look.window_background();
        i18n::set_language(&settings.appearance.language);
        set_look(look);
        let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Silentium".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(14.), px(14.))),
                }),
                window_background: background,
                // On macOS the title bar moves the window itself; see `titlebar::window_drag`.
                is_movable: !cfg!(target_os = "macos"),
                ..Default::default()
            },
            move |window, cx| {
                let view = cx.new(|cx| Silentium::new(settings, system_dark, window, cx));
                let observed = view.clone();
                window
                    .observe_window_appearance(move |window, cx| {
                        observed.update(cx, |this, cx| this.on_system_appearance(window, cx))
                    })
                    .detach();
                view
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
