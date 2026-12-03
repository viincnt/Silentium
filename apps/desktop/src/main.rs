mod app;
mod terminal;
mod theme;

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, point, px, size,
};

use app::Silentium;

fn main() {
    Application::new().run(|cx: &mut App| {
        theme::load_fonts(cx);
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
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(Silentium::new);
                let focus = view.read(cx).terminal.read(cx).focus.clone();
                window.focus(&focus);
                view
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
