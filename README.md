<div align="center">

# 🖥️ Silentium

> A terminal emulator written in Rust. Just the shell: it runs your own `$SHELL` and draws it on the GPU with GPUI.

<img alt="language" src="https://img.shields.io/badge/language-Rust-CE422B?style=for-the-badge&logo=rust&logoColor=white&labelColor=1a1b26" />
<img alt="ui" src="https://img.shields.io/badge/UI-GPUI-CE422B?style=for-the-badge&labelColor=1a1b26" />
<img alt="platform" src="https://img.shields.io/badge/tested%20on-macOS-CE422B?style=for-the-badge&labelColor=1a1b26" />
<img alt="status" src="https://img.shields.io/badge/status-0.1.0%20early-CE422B?style=for-the-badge&labelColor=1a1b26" />
<a href="#-license">
  <img alt="license" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-CE422B?style=for-the-badge&labelColor=1a1b26" />
</a>

</div>

---

## 📌 Overview

**Silentium** is a cross-platform desktop terminal emulator. It does not ship its own shell: it opens the one already on your machine (`$SHELL`) inside a pseudo-terminal, feeds the output to [`alacritty_terminal`](https://docs.rs/alacritty_terminal) for escape-sequence parsing and grid state, and renders the result with [GPUI](https://gpui.rs), the GPU-accelerated UI framework from Zed.

This is **0.1.0 and very incomplete**. It is usable for basic work (`vim` and `fastfetch` draw correctly), but it is a foundation, not a daily driver yet.

The repository is a pnpm workspace with two apps:

| App | Path | What it is |
| --- | --- | --- |
| Desktop | `apps/desktop` | The terminal itself (Rust crate) |
| Website | `apps/website` | The project site (not started) |

---

## ✅ What works today

- Spawns your default shell in a PTY and keeps it in sync with the window size.
- Full grid rendering: 16 ANSI colors, 256-color palette, true color, bold, italic, underline, inverse and wide characters.
- Keyboard: printable text, `Ctrl`+letter, `Alt` prefix, arrows (including application cursor mode), Home/End, PageUp/PageDown, Delete, Shift+Tab.
- Scrollback with the mouse wheel or trackpad, plus a draggable scrollbar. In full-screen programs (`vim`, `less`) the wheel sends arrow keys.
- Mouse selection (drag, double-click for a word, triple-click for a line), `Cmd+C` to copy and `Cmd+V` to paste, with bracketed paste support.
- Bundled [OpenMono Nerd](https://github.com/anomalyco/openmono) font, so nothing needs to be installed.

## 🚧 What does not work yet

- Tabs: the tab bar is a visual placeholder (`+`, `⌄` and `×` do nothing, and there is a single session).
- Mouse reporting to programs (for example `vim` with `mouse=a`), IME input, blinking cursor, tab title from the shell.
- Settings: font, size and colors are constants in the source.
- Linux and Windows builds are untested. Only macOS has been run.

---

## 🗺️ Roadmap

- [x] PTY + `$SHELL` + `alacritty_terminal` grid
- [x] GPUI window, title bar and tab bar shell
- [x] Keyboard, scrollback, scrollbar, selection and clipboard
- [ ] Draw the grid with a custom GPUI element instead of one `div` per run (performance on heavy output)
- [ ] Real tabs, with the title taken from the shell
- [ ] Mouse reporting, IME, cursor blinking and focus states
- [ ] Config file (font, size, colors)
- [ ] Linux and Windows builds
- [ ] Extract the emulator layer into a standalone public crate
- [ ] Website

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

Checks, from `apps/desktop`:

```sh
cargo fmt --check
cargo clippy --all-targets
cargo test
```

### Layout

```
apps/desktop/src/
├── main.rs            window setup
├── app.rs             root view: title bar, tab, layout
├── theme.rs           colors, palette, layout metrics, bundled font
└── terminal/
    ├── session.rs     PTY, $SHELL and alacritty_terminal (no UI code)
    ├── keys.rs        key press → bytes for the shell
    └── view.rs        grid drawing, input, scroll, selection, clipboard
```

---

## 🔤 Font

Silentium bundles **OpenMono Nerd** (`apps/desktop/assets/fonts`), built on Iosevka by Belleve Invis and published by Anomaly under the [SIL Open Font License 1.1](apps/desktop/assets/fonts/OFL.txt). Third-party icon licenses are in `apps/desktop/assets/fonts/licenses`.

---

## 📄 License

Licensed under either of

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option, following the convention used across the Rust ecosystem. The bundled font keeps its own license (see above).
