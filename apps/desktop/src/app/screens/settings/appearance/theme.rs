//! Mode as three cards, and the themes as a gallery of previews.

use gpui::{
    AnyElement, Context, Div, FontWeight, IntoElement, SharedString, Window, div, prelude::*, px,
    relative, rgb,
};
use lucide_static_svg::Icon;

use super::super::form::{note, section, setting};
use crate::app::Silentium;
use i18n::{Msg, t};
use settings::appearance::Mode;
use theme::{
    Scheme, builtin,
    family::{self, Family, Flavor},
    look,
    scheme::{Kind, mix},
    ui,
};
use ui::icon;

const MODES: [Mode; 3] = [Mode::System, Mode::Light, Mode::Dark];

/// The radius of a preview inside a card: the card's, less its border and
/// padding, so the two curves run side by side.
const INNER_R: f32 = 7.;

/// The width of a theme card, so the gallery lines up in columns.
const THEME_CARD_W: f32 = 152.;
const MODE_CARD_W: f32 = 196.;

/// A little window drawn in a scheme's colors: a title bar with its three
/// dots, a sidebar, and lines of text.
fn mini_window(s: &Scheme) -> Div {
    let (bg, fg) = (s.background.0, s.foreground.0);
    let chrome = mix(bg, fg, 0.06);
    let line = mix(bg, fg, 0.28);
    let faint = mix(bg, fg, 0.16);
    let dot = |c: u32| div().size(px(4.)).rounded_full().bg(rgb(c));
    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded_t(px(6.))
        .border_1()
        .border_color(rgb(mix(bg, fg, 0.14)))
        .bg(rgb(bg))
        .shadow_md()
        .child(
            div()
                .h(px(11.))
                .px(px(5.))
                .flex()
                .items_center()
                .gap(px(3.))
                .rounded_t(px(5.))
                .bg(rgb(chrome))
                .child(dot(s.ansi[1].0))
                .child(dot(s.ansi[3].0))
                .child(dot(s.ansi[2].0)),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .child(
                    div()
                        .w(px(22.))
                        .h_full()
                        .p(px(4.))
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .bg(rgb(chrome))
                        .child(div().h(px(3.)).w_full().rounded_full().bg(rgb(faint)))
                        .child(div().h(px(3.)).w(px(10.)).rounded_full().bg(rgb(faint))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .p(px(6.))
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .h(px(3.))
                                .w(relative(0.6))
                                .rounded_full()
                                .bg(rgb(line)),
                        )
                        .child(
                            div()
                                .h(px(3.))
                                .w(relative(0.85))
                                .rounded_full()
                                .bg(rgb(faint)),
                        )
                        .child(
                            div()
                                .h(px(3.))
                                .w(relative(0.45))
                                .rounded_full()
                                .bg(rgb(faint)),
                        ),
                ),
        )
}

fn mode_preview(mode: Mode) -> AnyElement {
    let (dark, light) = (builtin::dark(), builtin::light());
    // A backdrop a touch off the card, with a window standing in it, clear
    // of the sides so the card's rounded corners stay clean. `inset` is the
    // room on each side; (left, right) says which corners are the card's.
    let stage = |s: &Scheme, inset: f32, (left, right): (bool, bool)| {
        div()
            .size_full()
            .pt(px(14.))
            .px(px(inset))
            .when(left, |d| d.rounded_l(px(INNER_R)))
            .when(right, |d| d.rounded_r(px(INNER_R)))
            .bg(rgb(mix(s.background.0, s.foreground.0, 0.1)))
            .child(mini_window(s))
    };
    // System is one window cut down the middle: the whole picture is drawn
    // in each scheme, and each half shows its own side of it, so the two
    // line up to the pixel.
    let half = |s: &Scheme, right: bool| {
        div().w_1_2().h_full().relative().overflow_hidden().child(
            div()
                .absolute()
                .top_0()
                .when(right, |d| d.left(relative(-1.)))
                .when(!right, |d| d.left_0())
                .w(relative(2.))
                .h_full()
                .child(stage(s, 20., (true, true))),
        )
    };
    let body = match mode {
        Mode::Light => stage(&light, 20., (true, true)),
        Mode::Dark => stage(&dark, 20., (true, true)),
        Mode::System => div()
            .size_full()
            .flex()
            .child(half(&light, false))
            .child(half(&dark, true)),
    };
    div()
        .w_full()
        .h(px(80.))
        .overflow_hidden()
        .child(body)
        .into_any_element()
}

/// `~/code main ❯ ls`, its answer and the palette, in the scheme's colors.
fn terminal_preview(scheme: &Scheme) -> Div {
    let c = |i: usize| rgb(scheme.ansi[i].0);
    div()
        .h(px(80.))
        .px(px(10.))
        .py(px(9.))
        .flex()
        .flex_col()
        .justify_between()
        .rounded(px(INNER_R))
        .bg(rgb(scheme.background.0))
        .text_color(rgb(scheme.foreground.0))
        .font_family(look().font_family.clone())
        .text_size(px(9.5))
        .line_height(px(13.))
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .gap(px(4.))
                        .child(div().text_color(c(4)).child("~/code"))
                        .child(div().text_color(c(5)).child("main"))
                        .child(div().text_color(c(2)).child("❯"))
                        .child("ls"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(5.))
                        .child(div().text_color(c(4)).child("src"))
                        .child(div().text_color(c(3)).child("app.rs"))
                        .child(div().text_color(c(1)).child("err")),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(4.))
                        .child(div().text_color(c(2)).child("❯"))
                        .child(div().w(px(5.)).bg(rgb(scheme.cursor.0)).child(" ")),
                ),
        )
        .child(
            div()
                .flex()
                .gap(px(2.))
                .children((1..=7).map(|i| div().flex_1().h(px(6.)).rounded(px(1.5)).bg(c(i)))),
        )
}

/// A round badge with a check, on the corner of the card in use.
fn check_badge() -> Div {
    let colors = ui();
    div()
        .absolute()
        .top(px(9.))
        .right(px(9.))
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgb(colors.ring))
        .shadow_sm()
        .child(icon(Icon::Check).size(px(10.)).text_color(gpui::white()))
}

impl Silentium {
    pub(super) fn theme_section(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let mode_cards = div().flex().gap_3().children(MODES.iter().map(|&mode| {
            let (label, glyph) = match mode {
                Mode::System => (t(Msg::ModeSystem), Icon::Monitor),
                Mode::Light => (t(Msg::ModeLight), Icon::Sun),
                Mode::Dark => (t(Msg::ModeDark), Icon::Moon),
            };
            let selected = self.settings.appearance.mode == mode;
            card(
                SharedString::from(format!("mode-{label}")),
                mode_preview(mode),
                label,
                None,
                Some(glyph),
                selected,
                Some(MODE_CARD_W),
                None,
                cx.listener(move |this, _, window, cx| this.set_mode(mode, window, cx)),
            )
        }));

        let dark = self.theme_gallery(Kind::Dark, cx);
        let light = self.theme_gallery(Kind::Light, cx);
        let customize = self.colors_block(window, cx);
        section(
            t(Msg::Theme),
            vec![
                setting(t(Msg::ColorMode), t(Msg::ModeBlurb), mode_cards),
                setting(t(Msg::DarkTheme), t(Msg::DarkThemeBlurb), dark),
                setting(t(Msg::LightTheme), t(Msg::LightThemeBlurb), light),
                customize,
            ],
        )
    }

    /// The theme families made for `kind`, each as a miniature terminal, and
    /// under them the flavors of the one in use when it has several.
    fn theme_gallery(&mut self, kind: Kind, cx: &mut Context<Self>) -> AnyElement {
        let appearance = &self.settings.appearance;
        let current = match kind {
            Kind::Dark => appearance.dark.clone(),
            Kind::Light => appearance.light.clone(),
        };
        let modified = self.is_modified(&current);
        let families: Vec<Family> = family::families(&self.appearance_ui.themes)
            .into_iter()
            .filter(|f| f.has_kind(kind))
            .collect();

        let cards = div()
            .flex()
            .flex_wrap()
            .gap_3()
            .children(families.iter().map(|family| {
                let selected = family.contains(&current.name);
                let first = family
                    .of_kind(kind)
                    .next()
                    .expect("filtered to the families with this kind")
                    .scheme
                    .clone();
                let shown = if selected {
                    current.clone()
                } else {
                    first.clone()
                };
                let flavors: Vec<Flavor> = family.of_kind(kind).cloned().collect();
                let many = flavors.len() > 1;
                let label = match (
                    selected && many,
                    flavors.iter().find(|f| f.scheme.name == current.name),
                ) {
                    (true, Some(f)) => format!("{} · {}", family.name, f.label),
                    _ => family.name.clone(),
                };
                // The flavors of the one in use: a dot for each, in its colors.
                let dots = (selected && many).then(|| {
                    let colors = ui();
                    div()
                        .pb(px(8.))
                        .flex()
                        .justify_center()
                        .gap(px(6.))
                        .children(flavors.iter().enumerate().map(|(ix, f)| {
                            let on = f.scheme.name == current.name;
                            let scheme = f.scheme.clone();
                            div()
                                .id(SharedString::from(format!("flavor-{kind:?}-{ix}")))
                                .size(px(18.))
                                .rounded_full()
                                .border_2()
                                .border_color(rgb(if on { colors.ring } else { colors.border }))
                                .bg(rgb(f.scheme.background.0))
                                .cursor_pointer()
                                .child(
                                    div()
                                        .size_full()
                                        .rounded_full()
                                        .border_2()
                                        .border_color(rgb(f.scheme.background.0))
                                        .bg(rgb(f.scheme.ansi[4].0)),
                                )
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.pick_scheme(scheme.clone(), window, cx)
                                }))
                        }))
                        .into_any_element()
                });
                card(
                    SharedString::from(format!("theme-{kind:?}-{}", family.name)),
                    terminal_preview(&shown),
                    &label,
                    (selected && modified).then(|| t(Msg::Modified).to_owned()),
                    None,
                    selected,
                    Some(THEME_CARD_W),
                    dots,
                    cx.listener(move |this, _, window, cx| {
                        // Pressing the one in use keeps its flavor.
                        if !selected {
                            this.pick_scheme(first.clone(), window, cx)
                        }
                    }),
                )
            }));

        let credit = builtin::credit(&current.name);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(cards)
            .children(credit.map(|c| {
                note(format!(
                    "{} {} · {} · {}",
                    t(Msg::ColorsBy),
                    c.author,
                    c.project,
                    c.license
                ))
            }))
            .into_any_element()
    }
}

/// A pickable card: a preview over a label, ringed and badged when it is the
/// choice. `width` fixes its width; without one it shares the row.
#[allow(clippy::too_many_arguments)]
fn card(
    id: SharedString,
    preview: impl IntoElement,
    label: &str,
    detail: Option<String>,
    glyph: Option<Icon>,
    selected: bool,
    width: Option<f32>,
    footer: Option<AnyElement>,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let colors = ui();
    let tint = if selected { colors.text } else { colors.muted };
    div()
        .id(id.clone())
        .group(id.clone())
        .map(|s| match width {
            Some(w) => s.w(px(w)).flex_none(),
            None => s.flex_1().min_w(px(110.)),
        })
        .relative()
        .p(px(3.))
        .flex()
        .flex_col()
        .rounded_xl()
        .border_2()
        .border_color(rgb(if selected { colors.ring } else { colors.border }))
        .bg(rgb(colors.bg))
        .cursor_pointer()
        .when(!selected, |s| {
            s.hover(|s| s.border_color(rgb(colors.scrollbar)))
        })
        .on_click(on_click)
        .child(preview)
        .child(
            div()
                .h(px(28.))
                .px_1()
                .gap(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(rgb(tint))
                .when(!selected, |s| {
                    s.group_hover(id.clone(), |s| s.text_color(rgb(colors.text)))
                })
                .children(glyph.map(|g| icon(g).size(px(13.)).text_color(rgb(tint))))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(label.to_owned()),
                )
                .children(detail.map(|d| {
                    div()
                        .flex_none()
                        .text_color(rgb(colors.muted))
                        .child(format!("· {d}"))
                })),
        )
        .children(footer)
        .when(selected, |s| s.child(check_badge()))
        .into_any_element()
}
