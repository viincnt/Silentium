//! Changing how the window looks: the state the Appearance page keeps, and
//! the one road every change takes (edit, keep in range, save, redraw).

use std::{cell::Cell, rc::Rc};

use gpui::{
    AppContext, Bounds, Context, Entity, FocusHandle, Pixels, SharedString, Subscription, Window,
    WindowAppearance,
};

use super::{Content, Silentium};
use i18n::{self, Msg, t};
use settings::{Appearance, appearance::Mode};
use theme::{
    Scheme, builtin,
    library::{self, SaveError},
    scheme::{Hex, Kind, Slot},
    set_look,
};
use ui::{DropdownState, FieldEvent, TextField};

/// What the last use of "Save as theme" came to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notice {
    Saved,
    Problem(Msg),
}

pub(crate) struct AppearanceUi {
    pub dropdown: DropdownState,
    /// One field per color of the scheme in use.
    pub fields: Vec<(Slot, Entity<TextField>)>,
    /// The name for "Save as theme".
    pub name: Entity<TextField>,
    /// Every scheme there is, read when the page opens or the list changes.
    pub themes: Vec<Scheme>,
    /// The fonts, worked out the first time the list is opened.
    pub fonts: Option<FontList>,
    pub notice: Option<Notice>,
    /// The color editor is unfolded.
    pub colors_open: bool,
    /// Where the opacity slider was last drawn.
    pub opacity_track: Rc<Cell<Bounds<Pixels>>>,
    /// The opacity slider has the mouse.
    pub opacity_drag: bool,
    _subscriptions: Vec<Subscription>,
}

impl AppearanceUi {
    pub fn new(window: &Window, focus: FocusHandle, cx: &mut Context<Silentium>) -> Self {
        let mut subscriptions = Vec::new();
        let fields = Slot::all()
            .map(|slot| {
                let field = cx.new(|cx| TextField::new("#rrggbb", 96., true, cx));
                subscriptions.push(cx.subscribe_in(
                    &field,
                    window,
                    move |this, field, ev: &FieldEvent, window, cx| {
                        this.color_field_event(slot, field, ev, window, cx)
                    },
                ));
                (slot, field)
            })
            .collect();
        let name = cx.new(|cx| TextField::new(t(Msg::ThemeNameHint), 220., false, cx));
        subscriptions.push(cx.observe(&name, |this, _, cx| {
            if this.appearance_ui.notice.take().is_some() {
                cx.notify();
            }
        }));
        let search = cx.new(|cx| {
            let mut field = TextField::new(t(Msg::Search), 0., false, cx);
            field.bare = true;
            field
        });
        subscriptions.push(cx.subscribe(&search, |this, _, ev: &FieldEvent, cx| {
            if let FieldEvent::Changed = ev {
                this.appearance_ui.dropdown.search_changed();
                cx.notify();
            }
        }));
        Self {
            dropdown: DropdownState::new(search, focus),
            fields,
            name,
            themes: library::all(),
            fonts: None,
            notice: None,
            colors_open: false,
            opacity_track: Rc::new(Cell::new(Bounds::default())),
            opacity_drag: false,
            _subscriptions: subscriptions,
        }
    }
}

/// The font families of the system, the monospace ones first.
#[derive(Clone, Default)]
pub(crate) struct FontList {
    pub names: Vec<SharedString>,
    /// How many of `names`, from the start, are monospace.
    pub mono: usize,
}

fn system_fonts(cx: &mut Context<Silentium>) -> FontList {
    let system = cx.text_system().clone();
    let width = |family: &str, ch: char| {
        let id = system.resolve_font(&gpui::font(family.to_owned()));
        system
            .advance(id, gpui::px(16.), ch)
            .ok()
            .map(|s| f32::from(s.width))
    };
    let mut names: Vec<String> = system
        .all_font_names()
        .into_iter()
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    let (mono, other): (Vec<String>, Vec<String>) = names.into_iter().partition(|name| {
        matches!((width(name, 'i'), width(name, 'M')), (Some(i), Some(m)) if (i - m).abs() < 0.01)
    });
    FontList {
        mono: mono.len(),
        names: mono
            .into_iter()
            .chain(other)
            .map(SharedString::from)
            .collect(),
    }
}

pub(crate) fn is_dark_appearance(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

impl Silentium {
    /// The scheme in use.
    pub(crate) fn scheme(&self) -> &Scheme {
        self.settings.appearance.scheme(self.system_dark)
    }

    /// Makes every view draw with the settings as they are now.
    pub(crate) fn refresh_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let appearance = &self.settings.appearance;
        let look = appearance.look(self.system_dark);
        // The window's material changes AppKit state that calls back into
        // GPUI; inside this update the callbacks would be dropped (and the
        // blur never applied), so it is set on the next turn of the loop.
        let background = look.window_background();
        let handle = window.window_handle();
        let forced = match appearance.mode {
            Mode::System => None,
            Mode::Light => Some(false),
            Mode::Dark => Some(true),
        };
        cx.spawn(async move |_, cx| {
            cx.update_window(handle, |_, window, _| {
                super::material::force_appearance(window, forced);
                window.set_background_appearance(background);
                super::material::strengthen_blur(window);
            })
            .ok();
        })
        .detach();
        set_look(look);
        i18n::set_language(&appearance.language);
        crate::menubar::set_menus(cx);
        for tab in &self.tabs {
            if let Content::Terminal(terminal) = &tab.content {
                terminal.update(cx, |_, cx| cx.notify());
            }
        }
        cx.notify();
    }

    /// Edits the appearance and shows it, without saving (while dragging).
    pub(crate) fn apply_appearance(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Appearance),
    ) {
        edit(&mut self.settings.appearance);
        self.settings.appearance.clamp();
        self.refresh_look(window, cx);
    }

    /// Edits the appearance, saves it, and shows it.
    pub(crate) fn change_appearance(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Appearance),
    ) {
        self.apply_appearance(window, cx, edit);
        self.settings.save();
    }

    /// The system went light or dark.
    pub(crate) fn on_system_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = is_dark_appearance(window.appearance());
        if dark != self.system_dark {
            self.system_dark = dark;
            self.refresh_look(window, cx);
        }
    }

    pub(crate) fn set_mode(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        self.change_appearance(window, cx, |a| a.mode = mode);
    }

    /// Puts `scheme` in the slot of its kind.
    pub(crate) fn pick_scheme(
        &mut self,
        scheme: Scheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.change_appearance(window, cx, |a| match scheme.kind {
            Kind::Dark => a.dark = scheme,
            Kind::Light => a.light = scheme,
        });
    }

    /// Whether `scheme` differs from the saved theme of the same name.
    pub(crate) fn is_modified(&self, scheme: &Scheme) -> bool {
        !self
            .appearance_ui
            .themes
            .iter()
            .any(|saved| saved == scheme)
    }

    /// Whether the scheme in use is a theme the user saved (and may delete).
    pub(crate) fn scheme_is_user_theme(&self) -> bool {
        let name = &self.scheme().name;
        !builtin::is_builtin(name) && self.appearance_ui.themes.iter().any(|s| &s.name == name)
    }

    /// Takes back the edits of the scheme in use.
    pub(crate) fn discard_scheme_edits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.scheme();
        let original = self
            .appearance_ui
            .themes
            .iter()
            .find(|s| s.name == current.name && s.kind == current.kind)
            .cloned()
            .unwrap_or_else(|| match current.kind {
                Kind::Dark => builtin::dark(),
                Kind::Light => builtin::light(),
            });
        self.pick_scheme(original, window, cx);
    }

    pub(crate) fn save_scheme_as_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.appearance_ui.name.read(cx).text().trim().to_owned();
        let mut scheme = self.scheme().clone();
        scheme.name = name;
        let notice = match library::save(&scheme) {
            Ok(()) => {
                self.appearance_ui.themes = library::all();
                self.pick_scheme(scheme, window, cx);
                self.appearance_ui
                    .name
                    .update(cx, |f, cx| f.set_text("", cx));
                Notice::Saved
            }
            Err(SaveError::Empty) => Notice::Problem(Msg::NameEmpty),
            Err(SaveError::Builtin) => Notice::Problem(Msg::NameTaken),
            Err(SaveError::Io) => Notice::Problem(Msg::SaveFailed),
        };
        self.appearance_ui.notice = Some(notice);
        cx.notify();
    }

    /// Deletes the saved theme in use; the window goes back to the built-in one.
    pub(crate) fn delete_scheme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let scheme = self.scheme().clone();
        library::delete(&scheme.name);
        self.appearance_ui.themes = library::all();
        self.appearance_ui.notice = None;
        self.pick_scheme(
            match scheme.kind {
                Kind::Dark => builtin::dark(),
                Kind::Light => builtin::light(),
            },
            window,
            cx,
        );
    }

    pub(crate) fn restore_defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.change_appearance(window, cx, |a| *a = Appearance::default());
    }

    /// The fonts of the system, found on first use.
    pub(crate) fn system_fonts(&mut self, cx: &mut Context<Self>) -> FontList {
        if self.appearance_ui.fonts.is_none() {
            self.appearance_ui.fonts = Some(system_fonts(cx));
        }
        self.appearance_ui.fonts.clone().unwrap_or_default()
    }

    fn color_field_event(
        &mut self,
        slot: Slot,
        field: &Entity<TextField>,
        event: &FieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = field.read(cx).text().to_owned();
        let parsed = Hex::parse(&text);
        field.update(cx, |f, cx| {
            f.invalid = parsed.is_none() && !text.is_empty();
            cx.notify();
        });
        let Some(color) = parsed else { return };
        // While typing, wait for the whole color; Enter takes short ones too.
        let complete = text.trim_start_matches('#').len() == 6;
        if !complete && matches!(event, FieldEvent::Changed) {
            return;
        }
        let system_dark = self.system_dark;
        // Enter writes the color the way the file would, in full.
        if matches!(event, FieldEvent::Submitted) {
            field.update(cx, |f, cx| f.set_text(&color.to_string(), cx));
        }
        self.change_appearance(window, cx, |a| {
            a.scheme_mut(system_dark).set_color(slot, color)
        });
    }
}
