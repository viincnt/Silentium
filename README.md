<div align="center">

# 🖥️ Silentium

> A terminal emulator written in Rust. Just the shell: it runs your own `$SHELL` and draws it on the GPU with GPUI.

<img alt="language" src="https://img.shields.io/badge/language-Rust-CE422B?style=for-the-badge&logo=rust&logoColor=white&labelColor=1a1b26" />
<img alt="ui" src="https://img.shields.io/badge/UI-GPUI-CE422B?style=for-the-badge&labelColor=1a1b26" />
<img alt="platform" src="https://img.shields.io/badge/tested%20on-macOS-CE422B?style=for-the-badge&labelColor=1a1b26" />
<img alt="status" src="https://img.shields.io/badge/status-0.11.0%20early-CE422B?style=for-the-badge&labelColor=1a1b26" />
<a href="#-license">
  <img alt="license" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-CE422B?style=for-the-badge&labelColor=1a1b26" />
</a>

</div>

---

## 📌 Overview

**Silentium** is a cross-platform desktop terminal emulator. It does not ship its own shell: it opens the one already on your machine (`$SHELL`) inside a pseudo-terminal, feeds the output to [`alacritty_terminal`](https://docs.rs/alacritty_terminal) for escape-sequence parsing and grid state, and renders the result with [GPUI](https://gpui.rs), the GPU-accelerated UI framework from Zed.

This is **0.11.0 and still incomplete**. It is usable for basic work (`vim` and `fastfetch` draw correctly), but it is a foundation, not a daily driver yet.

The repository is a pnpm workspace with two apps and one shared package:

| App     | Path             | What it is                                                                                                                                        |
| ------- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| Desktop | `apps/desktop`   | The terminal itself (a Cargo workspace: the app and eight crates)                                                                                 |
| Website | `apps/website`   | The project site: landing page, docs placeholder, privacy and terms                                                                               |
| Brand   | `packages/brand` | What the two share: the app icon, and the sync script that feeds the site the version (from `Cargo.toml`) and the changelog (from `CHANGELOG.md`) |

---

## ✅ What works today

- Spawns your default shell in a PTY, starting in the directory the app was launched from (your home directory when opened from the Dock, Spotlight or Finder), and keeps it in sync with the window size.
- Full grid rendering, drawn by a single custom GPUI element (one quad per background run and one shaped line per text run, glyphs snapped to the cell grid): 16 ANSI colors, 256-color palette, true color, bold, italic, underline, inverse and wide characters.
- Keyboard: `Ctrl`+letter, `Alt` as Meta, arrows (including application cursor mode), Home/End, PageUp/PageDown, Delete, Shift+Tab. Text goes through the system input method, so dead keys and accents work (the pending accent is drawn at the cursor) and `Option` acts as Meta on macOS (`Option+b` / `Option+f` move by word, `Option+Backspace` deletes a word; the pending accent from a dead key still composes).
- A blinking cursor that stays solid while you type and respects programs that ask for a steady one.
- Mouse reporting for programs that ask for it (`vim` with `mouse=a`, `tmux`, `htop`): clicks, drags, motion and the wheel, in SGR, UTF-8 and legacy encodings. Hold `Shift` to select text instead.
- Window focus: a hollow cursor when the terminal is not focused, and focus events (mode 1004) for programs that ask for them.
- Scrollback with the mouse wheel or trackpad, plus a draggable scrollbar. In full-screen programs (`vim`, `less`) the wheel sends arrow keys. It keeps 5,000 lines by default; set it from off to 100,000 in Settings → Profiles → Terminal (fewer lines use less memory).
- `Cmd`+click on a link opens it in the browser.
- Mouse selection (drag, double-click for a word, triple-click for a line), `Cmd+C` to copy and `Cmd+V` to paste, with bracketed paste support.
- Tabs: open with `+` or `Cmd+T`, close with `×` or `Cmd+W`, switch with `Ctrl+Tab` / `Ctrl+Shift+Tab` or `Cmd+Shift+]` / `Cmd+Shift+[`. With many tabs they shrink to a minimum width and the strip scrolls; the chevron opens a menu with a new tab for each profile and the profile settings. Drag a tab to reorder it. A tab is named after the program running in it (or the title it sets). Closing the last tab quits.
- `clear` (and `Ctrl+L`) really clears: the scrollback is wiped too, through a terminfo entry the app builds and caches.
- A menu at the right of the title bar (settings, docs, update) and a settings screen with Appearance, Profiles, Shortcuts and About pages. Appearance is editable: light, dark or follow the system, every color (and your own saved themes), any installed font (searchable, monospace first), its size and line height, window opacity with blur, padding and language. It is kept in `~/.config/silentium/settings.toml` (themes in `themes/`).
- Profiles: besides the built-in one (your `$SHELL` as a login shell), add your own, each with the program it starts, its arguments, the directory it starts in (`~` works) and environment variables. Give each an icon (a Lucide glyph, or the [Devicon](https://devicon.dev) logo of a shell, system, language or tool) and a color: the brand's, the text's, one of 18 or any hex. One is the default for `Cmd+T`; the others open from the chevron menu. A program that cannot start falls back to your shell instead of failing.
- On macOS the window is dragged by an empty part of the title bar, handed to the system like a native one: it keeps up with a fast mouse and moves between displays of any scale.
- The macOS menu bar: Silentium (About, Settings…, Services, Hide, Quit), File (new and close tab), Window (next and previous tab) and Help (docs).
- Keyboard shortcuts you can change: Settings → Shortcuts lists them all (new, close and switch tabs, settings, about, docs, hide, quit). Click one, press the new keys and it is saved, in `[keybindings]` of `settings.toml`; a shortcut needs `Cmd`, `Ctrl` or `Option`, and one key cannot serve two shortcuts.
- Bundled [OpenMono Nerd](https://github.com/anomalyco/openmono) font, so nothing needs to be installed.

## 🚧 What does not work yet

- No new-tab-in-the-same-directory yet.
- Option is always Meta on macOS, so it no longer composes characters like `å` (a constant for now; it becomes a setting with the config file). Dead keys still work.
- Classic themes (Dracula, One Dark, Catppuccin and the like) are not bundled yet; save your own for now.
- A profile cannot have its own theme yet.
- Linux and Windows builds are untested. Only macOS has been run.

---

## 🗺️ Roadmap

- [x] PTY + `$SHELL` + `alacritty_terminal` grid
- [x] GPUI window, title bar and tab bar shell
- [x] Keyboard, scrollback, scrollbar, selection and clipboard
- [x] Draw the grid with a custom GPUI element instead of one `div` per run (performance on heavy output)
- [x] Tabs, with the title taken from the shell
- [x] Input method (dead keys, accents) and a blinking cursor
- [x] Mouse reporting and focus states (hollow cursor)
- [x] Settings screen, with an editable Appearance page and a config file (themes, colors, font, transparency)
- [x] Profiles: program, arguments, directory, environment variables, icon and color
- [x] The macOS menu bar, and shortcuts you can rebind
- [x] The app split into crates (storage, i18n, popup, assets, theme, settings, terminal, ui), so nothing depends on what sits above it
- [ ] A theme per profile
- [ ] Classic themes that come with the app
- [ ] Linux and Windows builds
- [ ] Extract the emulator layer into a standalone public crate
- [x] Website (landing page, privacy and terms; docs still to write)
- [ ] Write the docs

---

## 🧪 Development environment

- Rust (stable, edition 2024) and `cargo`
- Node.js and [pnpm](https://pnpm.io) for the workspace scripts
- macOS: Xcode with the Metal toolchain (GPUI compiles Metal shaders)

Setup on macOS:

```sh
xcodebuild -downloadComponent MetalToolchain
brew install pnpm
pnpm install
```

Run and build the terminal:

```sh
pnpm dev:desktop      # cargo run
pnpm build:desktop    # cargo build --release
```

Make an app you can keep in the Dock (macOS). It is signed ad hoc, so it runs on the machine that built it:

```sh
pnpm bundle:desktop   # apps/desktop/target/release/bundle/Silentium.app
pnpm install:desktop  # the same, copied to /Applications
```

Checks, from `apps/desktop`:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

### Layout

`apps/desktop` is a Cargo workspace. Each crate has one job and depends only
on the ones above it in this list; nothing depends on the app.

```
apps/desktop/
├── src/                 `silentium`, the app: window setup, the root view, the title bar
│   ├── main.rs            window setup, key bindings
│   ├── app.rs             root view: the tabs (shell or screen) and window actions
│   ├── menubar.rs         the macOS menu bar
│   ├── shortcuts.rs       every keyboard shortcut, its default key, and applying the user's keys
│   └── titlebar/          title bar: tab strip, window drag, menus
└── crates/
    ├── storage/         where config files live, atomic writes
    ├── i18n/            the names of every string the UI shows (en.rs: English text)
    ├── popup/           the motion of menus and lists
    ├── assets/          serves Lucide SVGs, Devicon logos and the icon to GPUI
    ├── theme/           schemes, built-in and saved themes, the look in use  (storage)
    ├── settings/        what the user chose (`settings.toml`), keybindings included  (theme, storage)
    ├── terminal/        PTY, emulator, input and display of a terminal  (theme)
    └── ui/              shared widgets, generic over their view  (assets, theme, popup, i18n)
```

Tests live next to the code they cover, in a `tests.rs` inside a folder named after the file (for example `keys.rs` and `keys/tests.rs`), so they can reach private items without crowding the source file. Tests that open a real shell are marked `#[ignore]`; run them with `cargo test -- --ignored`.

---

## 🔤 Font

Silentium bundles **OpenMono Nerd** (`apps/desktop/assets/fonts`), built on Iosevka by Belleve Invis and published by Anomaly under the [SIL Open Font License 1.1](apps/desktop/assets/fonts/OFL.txt). Third-party icon licenses are in `apps/desktop/assets/fonts/licenses`.

---

## 🏷️ Versioning

Silentium follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html). While the version is `0.x`, minor releases may change behavior; breaking changes are called out in the changelog.

Notable changes are recorded in [CHANGELOG.md](CHANGELOG.md), which follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Add an entry under `[Unreleased]` with every user-visible change, and move it under a version heading when releasing.

---

## 🎨 Icons

The interface icons are [Lucide](https://lucide.dev), embedded through the [`lucide-static-svg`](https://crates.io/crates/lucide-static-svg) crate, under the [ISC License](apps/desktop/assets/icons/LICENSE).

The logos a profile can wear (shells, systems, languages and tools) are from [Devicon](https://devicon.dev), in their one-color variant (`apps/desktop/assets/icons/devicon`), under the [MIT License](apps/desktop/assets/icons/devicon/LICENSE). They are trademarks of their owners and are used only to tell profiles apart.

---

## 📄 License

Licensed under either of

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option, following the convention used across the Rust ecosystem. The bundled font and icons keep their own licenses (see above).
