//! The Profiles page: how a new tab starts its shell.

use gpui::{AnyElement, div, prelude::*};

use super::form::{note, row, section};
use crate::{
    i18n::{Msg, t},
    terminal::shell_program,
};

pub fn profiles() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(section(
            t(Msg::DefaultProfile),
            vec![
                row(t(Msg::Shell), shell_program()),
                row(t(Msg::Arguments), t(Msg::LoginShell)),
                row(t(Msg::StartsIn), t(Msg::StartsInValue)),
            ],
        ))
        .child(note(t(Msg::ProfilesNote)))
        .into_any_element()
}
