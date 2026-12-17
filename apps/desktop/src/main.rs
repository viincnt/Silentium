// No console window behind the app on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod menubar;
mod shortcuts;
mod titlebar;

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px,
    size,
};

use app::Silentium;
use assets::Assets;
use settings::Settings;
use theme::set_look;

fn main() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        updater::install::cleanup();
        theme::load_fonts(cx);
        let settings = Settings::load();
        i18n::set_language(&settings.appearance.language);
        menubar::install(&settings.keybindings, cx);
        let system_dark = app::is_dark_appearance(cx.window_appearance());
        let look = settings.appearance.look(system_dark);
        let background = look.window_background();
        set_look(look);
        let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Silentium".into()),
                    // The app draws its own title bar: the tabs sit in it, with
                    // the traffic lights on macOS and drawn buttons on Windows.
                    appears_transparent: cfg!(any(target_os = "macos", target_os = "windows")),
                    traffic_light_position: cfg!(target_os = "macos")
                        .then(|| point(px(14.), px(14.))),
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
