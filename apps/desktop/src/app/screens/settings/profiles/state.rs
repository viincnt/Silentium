//! What the Profiles page keeps while it is open: which profile is unfolded
//! for editing, and the text fields that edit it.

use gpui::{AppContext, Context, Entity, Subscription, Window};

use crate::{
    app::Silentium,
    i18n::{Msg, t},
    settings::EnvVar,
    ui::{FieldEvent, TextField},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Name,
    Shell,
    Args,
    Dir,
    /// A color typed by hand.
    Color,
}

/// The two fields of one environment variable.
pub(super) struct EnvRow {
    pub name: Entity<TextField>,
    pub value: Entity<TextField>,
}

pub(crate) struct ProfilesUi {
    /// The profile unfolded for editing, by place in the list.
    pub(super) open: Option<usize>,
    /// The profile the fields were last filled from; they are filled again
    /// when it is not `open`.
    pub(super) shown: Option<usize>,
    pub(super) fields: Vec<(Field, Entity<TextField>)>,
    /// One row for each variable of the open profile.
    pub(super) env: Vec<EnvRow>,
    _subscriptions: Vec<Subscription>,
    _env_subscriptions: Vec<Subscription>,
}

impl ProfilesUi {
    pub fn new(window: &Window, cx: &mut Context<Silentium>) -> Self {
        let specs = [
            (Field::Name, t(Msg::ProfileNameHint), false),
            (Field::Shell, t(Msg::ShellHint), true),
            (Field::Args, t(Msg::ArgumentsHint), true),
            (Field::Dir, t(Msg::StartsInHint), true),
            (Field::Color, "#rrggbb", true),
        ];
        let mut subscriptions = Vec::new();
        let fields = specs
            .into_iter()
            .map(|(kind, hint, monospace)| {
                let field = cx.new(|cx| TextField::new(hint, 0., monospace, cx));
                subscriptions.push(cx.subscribe_in(
                    &field,
                    window,
                    move |this, field, ev: &FieldEvent, _, cx| {
                        if let FieldEvent::Changed = ev {
                            this.profile_field_changed(kind, field, cx);
                        }
                    },
                ));
                (kind, field)
            })
            .collect();
        Self {
            open: None,
            shown: None,
            fields,
            env: Vec::new(),
            _subscriptions: subscriptions,
            _env_subscriptions: Vec::new(),
        }
    }

    pub(super) fn field(&self, kind: Field) -> Entity<TextField> {
        self.fields
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, f)| f.clone())
            .expect("every kind of field is made in `new`")
    }

    /// Makes one row of fields for each of `vars`, filled with them.
    pub(super) fn rebuild_env(
        &mut self,
        vars: &[EnvVar],
        window: &Window,
        cx: &mut Context<Silentium>,
    ) {
        self.env.clear();
        self._env_subscriptions.clear();
        for (row, var) in vars.iter().enumerate() {
            let name = cx.new(|cx| TextField::new(t(Msg::EnvNameHint), 0., true, cx));
            let value = cx.new(|cx| TextField::new(t(Msg::EnvValueHint), 0., true, cx));
            name.update(cx, |f, cx| f.set_text(&var.name, cx));
            value.update(cx, |f, cx| f.set_text(&var.value, cx));
            for field in [&name, &value] {
                self._env_subscriptions.push(cx.subscribe_in(
                    field,
                    window,
                    move |this, _, ev: &FieldEvent, _, cx| {
                        if let FieldEvent::Changed = ev {
                            this.profile_env_changed(row, cx);
                        }
                    },
                ));
            }
            self.env.push(EnvRow { name, value });
        }
    }
}
