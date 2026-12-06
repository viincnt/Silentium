//! Changing the profiles: every change is made on the list, saved, and drawn.

use gpui::{Context, Entity, Window};

use super::state::Field;
use crate::{
    app::Silentium,
    i18n::{Msg, t},
    settings::{EnvVar, Profile},
    theme::scheme::Hex,
    ui::{AUTO, TextField},
};

impl Silentium {
    /// The place of the profile being edited, kept inside the list.
    pub(super) fn open_profile(&self) -> Option<usize> {
        let last = self.settings.profiles.list.len() - 1;
        self.profiles_ui.open.map(|ix| ix.min(last))
    }

    /// Unfolds the profile at `ix`, or folds it when it is the one open.
    pub(super) fn toggle_profile(&mut self, ix: usize, cx: &mut Context<Self>) {
        let ui = &mut self.profiles_ui;
        ui.open = if ui.open == Some(ix) { None } else { Some(ix) };
        cx.notify();
    }

    pub(super) fn add_profile(&mut self, cx: &mut Context<Self>) {
        self.profiles_ui.open = Some(self.settings.profiles.add(t(Msg::NewProfileName)));
        self.save_profiles(cx);
    }

    pub(super) fn duplicate_profile(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.profiles_ui.open = Some(self.settings.profiles.duplicate(ix));
        self.save_profiles(cx);
    }

    pub(super) fn delete_profile(&mut self, ix: usize, cx: &mut Context<Self>) {
        if self.settings.profiles.remove(ix) {
            self.profiles_ui.open = None;
            self.save_profiles(cx);
        }
    }

    pub(super) fn make_default_profile(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.settings.profiles.set_default(ix);
        self.save_profiles(cx);
    }

    pub(super) fn set_profile_icon(&mut self, ix: usize, icon: &str, cx: &mut Context<Self>) {
        self.settings.profiles.list[ix].icon = icon.to_owned();
        self.save_profiles(cx);
    }

    /// Picks a color; picking the one in use goes back to automatic.
    pub(super) fn set_profile_color(&mut self, ix: usize, color: &str, cx: &mut Context<Self>) {
        let profile = &mut self.settings.profiles.list[ix];
        profile.color = if profile.color.eq_ignore_ascii_case(color) {
            AUTO.to_owned()
        } else {
            color.to_owned()
        };
        self.save_profiles(cx);
    }

    pub(super) fn add_env(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.settings.profiles.list[ix].env.push(EnvVar::default());
        self.save_profiles(cx);
    }

    pub(super) fn remove_env(&mut self, ix: usize, row: usize, cx: &mut Context<Self>) {
        let env = &mut self.settings.profiles.list[ix].env;
        if row < env.len() {
            env.remove(row);
            self.save_profiles(cx);
        }
    }

    /// A field of the editor changed: put its text in the profile.
    pub(super) fn profile_field_changed(
        &mut self,
        kind: Field,
        field: &Entity<TextField>,
        cx: &mut Context<Self>,
    ) {
        let Some(ix) = self.open_profile() else {
            return;
        };
        let text = field.read(cx).text().to_owned();
        let profiles = &mut self.settings.profiles;
        let valid = match kind {
            // A name that is empty or taken is not kept; the field says so.
            Field::Name => profiles.rename(ix, &text),
            Field::Shell => {
                let shell = text.trim();
                profiles.list[ix].shell = shell.to_owned();
                shell_exists(shell)
            }
            Field::Args => {
                profiles.list[ix].args = Profile::parse_args(&text);
                true
            }
            Field::Dir => {
                profiles.list[ix].dir = text.trim().to_owned();
                true
            }
            // Half a color is not kept; clearing the field is automatic.
            Field::Color => match text.trim() {
                "" => {
                    profiles.list[ix].color = AUTO.to_owned();
                    true
                }
                typed => match Hex::parse(typed) {
                    Some(hex) => {
                        profiles.list[ix].color = hex.to_string();
                        true
                    }
                    None => false,
                },
            },
        };
        field.update(cx, |f, _| f.invalid = !valid);
        self.save_profiles(cx);
    }

    /// A field of the variable in `row` changed.
    pub(super) fn profile_env_changed(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(ix) = self.open_profile() else {
            return;
        };
        let Some(fields) = self.profiles_ui.env.get(row) else {
            return;
        };
        let name = fields.name.read(cx).text().to_owned();
        let value = fields.value.read(cx).text().to_owned();
        if let Some(var) = self.settings.profiles.list[ix].env.get_mut(row) {
            *var = EnvVar { name, value };
            self.save_profiles(cx);
        }
    }

    fn save_profiles(&mut self, cx: &mut Context<Self>) {
        self.settings.save();
        cx.notify();
    }

    /// Fills the fields from the open profile. A field that is being typed
    /// in is left alone, unless the profile changed under it.
    pub(super) fn sync_profile_fields(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(ix) = self.open_profile() else {
            self.profiles_ui.shown = None;
            return;
        };
        let switched = self.profiles_ui.shown != Some(ix);
        self.profiles_ui.shown = Some(ix);
        let profile = self.settings.profiles.list[ix].clone();
        if switched || self.profiles_ui.env.len() != profile.env.len() {
            self.profiles_ui.rebuild_env(&profile.env, window, cx);
        }
        for (kind, field) in &self.profiles_ui.fields {
            if !switched && field.read(cx).focus.is_focused(window) {
                continue;
            }
            let text = match kind {
                Field::Name => profile.name.clone(),
                Field::Shell => profile.shell.clone(),
                Field::Args => profile.args_line(),
                Field::Dir => profile.dir.clone(),
                // Only a color typed or picked shows; "Auto" and "Text" do not.
                Field::Color => Hex::parse(&profile.color)
                    .map(|hex| hex.to_string())
                    .unwrap_or_default(),
            };
            let invalid = *kind == Field::Shell && !shell_exists(&profile.shell);
            field.update(cx, |f, cx| {
                f.invalid = invalid;
                f.set_text(&text, cx);
            });
        }
    }
}

/// Whether a shell the user typed can be found: empty is `$SHELL`, a name
/// is looked up in the path later, and a path has to be a file.
fn shell_exists(shell: &str) -> bool {
    !shell.contains('/') || std::path::Path::new(shell).is_file()
}
