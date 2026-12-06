//! The language of the UI, and going back to the defaults.

use gpui::{AnyElement, Context, SharedString};
use lucide_static_svg::Icon;

use super::{
    super::form::{button_with, section, setting_inline},
    dropdown_state,
};
use crate::{
    app::Silentium,
    i18n::{LANGUAGES, Msg, t},
    ui::{Dropdown, dropdown, handler, pick_handler},
};

impl Silentium {
    pub(super) fn language_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let code = self.settings.appearance.language.clone();
        let selected = LANGUAGES.iter().position(|(c, _)| *c == code).unwrap_or(0);
        let options: Vec<SharedString> = LANGUAGES.iter().map(|(_, n)| (*n).into()).collect();
        let language = dropdown(
            Dropdown {
                id: "language",
                label: LANGUAGES[selected].1.into(),
                options,
                sections: Vec::new(),
                selected: Some(selected),
                width: 240.,
                font_preview: false,
            },
            dropdown_state,
            &self.appearance_ui.dropdown,
            pick_handler(|this, ix, window, cx| {
                let code = LANGUAGES[ix].0.to_owned();
                this.change_appearance(window, cx, |a| a.language = code);
            }),
            cx,
        );
        section(
            t(Msg::Language),
            vec![setting_inline(
                t(Msg::Language),
                t(Msg::LanguageNote),
                language,
            )],
        )
    }

    pub(super) fn reset_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let restore = button_with(
            "restore-defaults",
            Some(Icon::RotateCcw),
            t(Msg::Restore),
            handler(|this, window, cx| this.restore_defaults(window, cx)),
            cx,
        );
        section(
            t(Msg::Reset),
            vec![setting_inline(
                t(Msg::RestoreDefaults),
                t(Msg::RestoreDefaultsBlurb),
                restore,
            )],
        )
    }
}
