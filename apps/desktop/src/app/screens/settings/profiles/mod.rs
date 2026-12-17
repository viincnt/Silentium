//! The Profiles page: the built-in profile and the user's own, each a card
//! that unfolds into its editor.
//!
//! - `state`: which card is unfolded and the fields that edit it
//! - `edit`: the changes that can be made to the list
//!
//! This file draws the page. It reads and changes `settings.profiles` only
//! through `edit`.

mod edit;
mod state;

pub(crate) use state::ProfilesUi;

use gpui::{AnyElement, Context, FontWeight, SharedString, Window, div, prelude::*, px, rgb, rgba};
use lucide_static_svg::Icon;

use super::form::{
    block, button_with, cards, handler, header_action, note, section, setting_icon, setting_inline,
};
use crate::app::Silentium;
use i18n::{Msg, t};
use state::Field;
use theme::ui;
use ui::{
    AUTO, GROUPS, Glyph, MONO, PALETTE, glyph, icon, icon_button, profile_color, profile_icon,
    stepper, switch,
};

/// What a card shows of a profile.
struct Card {
    ix: usize,
    name: SharedString,
    /// The program, or what it stands for.
    path: SharedString,
    default: bool,
    builtin: bool,
    icon: &'static Glyph,
    /// What the settings keep: a hex, [`AUTO`] or [`MONO`].
    color_setting: String,
    /// The color the icon is drawn in; `None` is the color of the text.
    color: Option<u32>,
    open: bool,
}

impl Silentium {
    pub(super) fn profiles_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.sync_profile_fields(window, cx);
        let open = self.open_profile();
        let default = self.settings.profiles.default_index();
        let items: Vec<Card> = self
            .settings
            .profiles
            .list
            .iter()
            .enumerate()
            .map(|(ix, p)| Card {
                ix,
                name: p.name.clone().into(),
                path: if p.shell.is_empty() {
                    terminal::Launch::default().program().into()
                } else {
                    p.shell.clone().into()
                },
                default: ix == default,
                builtin: p.builtin,
                icon: profile_icon(&p.icon),
                color_setting: p.color.clone(),
                color: profile_color(&p.icon, &p.color),
                open: open == Some(ix),
            })
            .collect();

        let (built_in, custom): (Vec<_>, Vec<_>) = items.into_iter().partition(|c| c.builtin);
        let add = header_action(
            "profiles-add",
            Icon::Plus,
            t(Msg::NewProfile),
            handler(|this, _, cx| this.add_profile(cx)),
            cx,
        );

        let built_in: Vec<AnyElement> = built_in.into_iter().map(|c| self.card(c, cx)).collect();
        let mut custom: Vec<AnyElement> = custom.into_iter().map(|c| self.card(c, cx)).collect();
        if custom.is_empty() {
            custom.push(
                div()
                    .h(px(72.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(rgb(ui().muted))
                    .child(t(Msg::NoCustomProfiles))
                    .into_any_element(),
            );
        }

        let mut page = div().flex().flex_col().gap_6();
        if !built_in.is_empty() {
            page = page.child(cards(t(Msg::BuiltIn), None, built_in));
        }
        page.child(cards(t(Msg::Custom), Some(add), custom))
            .child(note(t(Msg::ProfilesNote)))
            .child(self.terminal_section(cx))
            .into_any_element()
    }

    /// What every tab shares, whichever profile it started from.
    fn terminal_section(&self, cx: &mut Context<Self>) -> AnyElement {
        let terminal = &self.settings.terminal;
        let lines = stepper(
            "scrollback",
            scrollback_label(terminal.scrollback),
            terminal
                .less_scrollback()
                .map(|n| handler(move |this, _, cx| this.set_scrollback(n, cx))),
            terminal
                .more_scrollback()
                .map(|n| handler(move |this, _, cx| this.set_scrollback(n, cx))),
            cx,
        );
        section(
            t(Msg::Terminal),
            vec![setting_icon(
                Icon::ListOrdered,
                t(Msg::Scrollback),
                t(Msg::ScrollbackBlurb),
                lines,
            )],
        )
    }

    /// A profile: its header, and its editor when it is unfolded.
    fn card(&self, card: Card, cx: &mut Context<Self>) -> AnyElement {
        let colors = ui();
        let ix = card.ix;
        let open = card.open;
        let header = div()
            .id(SharedString::from(format!("profile-{ix}")))
            .group(SharedString::from(format!("profile-{ix}")))
            .h(px(64.))
            .px_4()
            .gap_3()
            .flex()
            .items_center()
            .cursor_pointer()
            // The card does not clip, so the hover has the corners of the
            // card; a card that is unfolded goes on below the header.
            .when(open, |s| s.rounded_t_xl())
            .when(!open, |s| s.rounded_xl())
            .hover(|s| s.bg(rgb(colors.hover)))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_profile(ix, cx)))
            .child(
                div()
                    .size(px(32.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .bg(rgb(colors.bg))
                    // A colored icon sits on a faint wash of its color.
                    .when_some(card.color, |s, c| s.bg(tint(c, 0x24)))
                    .child(
                        glyph(card.icon)
                            .size(px(18.))
                            .text_color(rgb(card.color.unwrap_or(colors.text))),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child(div().truncate().child(card.name.clone()))
                            .when(card.default, |s| {
                                s.child(
                                    div()
                                        .px_1p5()
                                        .rounded_md()
                                        .bg(rgb(colors.hover))
                                        .text_xs()
                                        .text_color(rgb(colors.muted))
                                        .child(t(Msg::DefaultBadge).to_uppercase()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.muted))
                            .truncate()
                            .child(card.path.clone()),
                    ),
            )
            .child(
                icon(if open { Icon::ChevronUp } else { Icon::Pencil })
                    .size(px(14.))
                    .group_hover(SharedString::from(format!("profile-{ix}")), |s| {
                        s.text_color(rgb(colors.text))
                    }),
            );
        div()
            .flex()
            .flex_col()
            .child(header)
            .when(open, |s| s.child(self.editor(ix, &card, cx)))
            .into_any_element()
    }

    fn editor(&self, ix: usize, card: &Card, cx: &mut Context<Self>) -> AnyElement {
        let (default, builtin) = (card.default, card.builtin);
        let colors = ui();
        let ui_state = &self.profiles_ui;
        let labeled = |label: &'static str, field: AnyElement| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_xs().font_weight(FontWeight::MEDIUM).child(label))
                .child(field)
        };
        let field = |kind| ui_state.field(kind).into_any_element();

        let env_rows = ui_state
            .env
            .iter()
            .enumerate()
            .map(|(row, fields)| {
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(fields.name.clone()))
                    .child(div().text_color(rgb(colors.muted)).child("="))
                    .child(div().flex_1().min_w_0().child(fields.value.clone()))
                    .child(
                        icon_button(format!("profile-env-remove-{row}"), Icon::X, 26., 14.)
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.remove_env(ix, row, cx)),
                            ),
                    )
            })
            .collect::<Vec<_>>();

        let icons = self.icon_picker(ix, card, cx);
        let colors_picker = self.color_picker(ix, card, cx);

        let mut actions = vec![button_with(
            "profile-duplicate",
            Some(Icon::Copy),
            t(Msg::Duplicate),
            handler(move |this, _, cx| this.duplicate_profile(ix, cx)),
            cx,
        )];
        if !builtin && self.settings.profiles.list.len() > 1 {
            actions.push(button_with(
                "profile-delete",
                Some(Icon::Trash),
                t(Msg::DeleteProfile),
                handler(move |this, _, cx| this.delete_profile(ix, cx)),
                cx,
            ));
        }

        div()
            .flex()
            .flex_col()
            .border_t_1()
            .border_color(rgb(colors.border))
            .child(block(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(labeled(t(Msg::ProfileName), field(Field::Name)))
                            .child(labeled(t(Msg::Shell), field(Field::Shell))),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(labeled(t(Msg::Arguments), field(Field::Args)))
                            .child(labeled(t(Msg::StartsIn), field(Field::Dir))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(t(Msg::EnvVars)),
                                    )
                                    .child(header_action(
                                        "profile-env-add",
                                        Icon::Plus,
                                        t(Msg::AddVariable),
                                        handler(move |this, _, cx| this.add_env(ix, cx)),
                                        cx,
                                    )),
                            )
                            .children(env_rows),
                    )
                    .child(labeled(t(Msg::ProfileColor), colors_picker))
                    .child(labeled(t(Msg::ProfileIcon), icons)),
            ))
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb(colors.border))
                    .child(setting_inline(
                        t(Msg::SetDefault),
                        t(Msg::SetDefaultBlurb),
                        switch(
                            "profile-default",
                            default,
                            handler(move |this, _, cx| this.make_default_profile(ix, cx)),
                            cx,
                        ),
                    )),
            )
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb(colors.border))
                    .child(block(div().flex().gap_2().children(actions))),
            )
            .into_any_element()
    }

    /// Every icon, by group. Each is drawn in the color the profile would
    /// give it, so "Auto" shows the logos in the colors of their brands.
    fn icon_picker(&self, ix: usize, card: &Card, cx: &mut Context<Self>) -> AnyElement {
        let colors = ui();
        let selected = card.icon.name;
        let groups = GROUPS.map(|(title, glyphs)| {
            let cells = glyphs.iter().map(|g| {
                let name = g.name;
                let on = name == selected;
                let tint_color = profile_color(name, &card.color_setting).unwrap_or(colors.text);
                div()
                    .id(SharedString::from(format!("profile-icon-{name}")))
                    .size(px(34.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(if on { colors.ring } else { colors.card }))
                    .when(on, |s| s.bg(rgb(colors.hover)))
                    .cursor_pointer()
                    .when(!on, |s| s.hover(|s| s.bg(rgb(colors.hover))))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.set_profile_icon(ix, name, cx)),
                    )
                    .child(glyph(g).size(px(18.)).text_color(rgb(tint_color)))
            });
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(colors.muted))
                        .child(t(title)),
                )
                .child(div().flex().flex_wrap().gap_1().children(cells))
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(groups)
            .into_any_element()
    }

    /// "Auto", "Text", a color typed by hand, and the palette.
    fn color_picker(&self, ix: usize, card: &Card, cx: &mut Context<Self>) -> AnyElement {
        let colors = ui();
        let setting = card.color_setting.trim().to_ascii_lowercase();
        let mode = |id: &'static str, label: &'static str, value: &'static str, on: bool| {
            div()
                .id(id)
                .h(px(28.))
                .px_3()
                .flex()
                .items_center()
                .rounded_md()
                .border_1()
                .border_color(rgb(if on { colors.ring } else { colors.border }))
                .when(on, |s| s.bg(rgb(colors.hover)))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(if on { colors.text } else { colors.muted }))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.hover)))
                .on_click(cx.listener(move |this, _, _, cx| this.set_profile_color(ix, value, cx)))
                .child(label)
        };
        let swatches = PALETTE.map(|hex| {
            let value = profile_color(AUTO, hex).unwrap_or(colors.text);
            let on = setting == hex;
            div()
                .id(SharedString::from(format!("profile-color-{hex}")))
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_2()
                .border_color(rgb(if on { value } else { colors.card }))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.set_profile_color(ix, hex, cx)))
                .child(
                    div()
                        .size(px(if on { 14. } else { 18. }))
                        .rounded_full()
                        .bg(rgb(value)),
                )
        });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(mode(
                        "profile-color-auto",
                        t(Msg::ColorAuto),
                        AUTO,
                        setting.is_empty(),
                    ))
                    .child(mode(
                        "profile-color-mono",
                        t(Msg::ColorMono),
                        MONO,
                        setting == MONO,
                    ))
                    .child(
                        div()
                            .w(px(104.))
                            .child(self.profiles_ui.field(Field::Color)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.muted))
                            .child(t(Msg::ColorAutoNote)),
                    ),
            )
            .child(div().flex().flex_wrap().gap_1().children(swatches))
            .into_any_element()
    }
}

/// `color` with `alpha` (0..=255), for a background that lets the card show.
fn tint(color: u32, alpha: u32) -> gpui::Rgba {
    rgba((color << 8) | alpha)
}

/// `5,000 lines`, or `Off` when no history is kept.
fn scrollback_label(lines: usize) -> SharedString {
    if lines == 0 {
        return t(Msg::ScrollbackOff).into();
    }
    let digits = lines.to_string();
    let mut grouped = String::new();
    for (ix, digit) in digits.chars().enumerate() {
        if ix > 0 && (digits.len() - ix).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{grouped} {}", t(Msg::ScrollbackLines)).into()
}
