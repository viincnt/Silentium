# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.1.2] - 2026-12-18

### Fixed

- On Windows the shortcuts were written with `⌘` and waited for the Windows
  key. They now start with keys Windows uses, shown as words: `Ctrl+Shift+T`
  (new tab), `Ctrl+Shift+W` (close), `Ctrl+,` (settings), `Ctrl+Tab` and
  `Ctrl+Shift+Tab` (switch), `Ctrl+Shift+Q` (quit). Copy and paste are
  `Ctrl+Shift+C` and `Ctrl+Shift+V`, so `Ctrl+C` still interrupts, and a link
  opens with `Ctrl+click`. The settings texts and the profile menu name the
  keys of the system, and the Hide shortcuts are listed on macOS only.
- Dropdowns stay inside the window: near its bottom edge a list now moves up
  instead of running off the screen.

### Added

- Five more languages besides English: French, Portuguese, Portuguese
  (Portugal), Spanish and Italian, in Settings → Appearance → Language. The
  names of the normal-mode commands are still in English.
- The docs are now complete: getting started, using the app, normal mode,
  customizing, a reference and the project's own pages, each with an icon.

## [1.1.1] - 2026-12-17

### Added

- The keys of normal mode can be seen and changed in Settings → Shortcuts,
  in a new *Normal mode* tab next to *App*. Every command is listed in a
  group (moving, scrolling, searching, selecting, links and the rest); click
  one, type its keys (up to three, like `gg` or `Ctrl+D`) and wait a moment.
  Keys another command already uses, or starts with, are refused. They are
  saved in `settings.toml` under `[normal_keys]`.
- `F1` or `g?` in normal mode lists the keys in use.
- A search in normal mode marks every match on screen, not only the current
  one, until `Esc`.
- `p` pastes the clipboard into the shell and leaves normal mode.
- Marks: `m` and a letter remember a place, `'` and the letter goes back to it.
- A frame counter (`Ctrl+Alt+F`, or Window → Show the frame counter): frames
  per second, what building the views and the terminal grid take, and the
  longest wait between frames, to find out why something feels slow.

### Changed

- The Shortcuts page is split into two tabs, and *Reset all* acts on the one
  shown.

## [1.1.0] - 2026-12-17

### Added

- Normal mode, with the keys of vi and Vimium. `Ctrl+Shift+Space` (also in the
  Window menu, and rebindable in Settings → Shortcuts → Terminal) turns it on:
  no key reaches the shell, and a label in the corner says so. Motions move a
  cursor over the screen and its history, with a count (`5j`): `h` `j` `k` `l`,
  `w` `b` `e`, `W` `B` `E`, `0` `^` `$`, `H` `M` `L`, `{` `}`, `%`; `gg` and `G`
  go to the top and the bottom; `d` and `u`, or `Ctrl+D` and `Ctrl+U`, move half
  a screen, `Ctrl+F` and `Ctrl+B` a whole one. `/` and `?` search (the case
  does not matter until you type a capital), `n` and `N` go to the next and
  the previous match. `v`, `V` and `Ctrl+V` select by character, line and
  block, `y` copies, `yy` copies the line. `f` puts a letter on every link on
  screen and opens the one you type; `F` and `yf` copy it. `Esc` lets go of
  what is going on and, when nothing is, leaves; `i` leaves at once.
- A dialog for a new release, with its notes, *Download and install* and
  *Later*. It shows once for each version: *Later* is remembered in
  `settings.toml` (`[updates] dismissed`) until a newer release comes out. The
  download and the install go on in the dialog.
- A sound, and when the window is behind others a notification of the system
  (the notification center on macOS, a toast on Windows), when a check finds
  an update.
- The app looks again every six hours while it runs, not only when it starts.

### Changed

- *Check on start* in Settings → About is now *Check automatically*, since it
  covers those later checks as well.
- A check that was not asked for and fails, or finds nothing, no longer
  clears an update that an earlier one found.

### Fixed

- On macOS, after an update the new app took a Dock icon of its own and the
  one you had pinned stayed behind. The new app now opens once the old one has
  quit, so it takes the pinned icon.

## [1.0.3] - 2026-12-17

### Fixed

- On Windows the minimize, maximize and close buttons all maximized the
  window. The title bar as a whole was the drag area, and the buttons were
  inside it, so Windows took a press on them for a press on the bar. The drag
  area is now only the empty parts of the bar (beside the tabs), and the
  buttons stand on their own.

## [1.0.2] - 2026-12-17

### Added

- Releases are signed. `SHA256SUMS.txt` comes with `SHA256SUMS.txt.sig`, an
  Ed25519 signature made by the release workflow with a key kept as a secret
  on GitHub; the public half is built into the app. An update is installed
  only if that signature is valid, and then only if the zip matches its
  checksum. Before this, the checksum came from the same place as the file, so
  it showed the download was whole but not who published it. The workflow
  stops if it cannot sign. Versions before 1.0.2 do not check it.
- A dot on the menu button of the title bar, and the new version beside
  *Update* in the menu, when the check at start finds an update. Before, it was
  only shown in Settings → About.

### Changed

- The notes of an update are shown as text (headings, bullets, paragraphs)
  and not as raw Markdown.
- The website is linted with ESLint instead of Biome.

### Fixed

- On Windows the window could not be dragged and its minimize, maximize and
  close buttons did nothing: the focusable window around the title bar took
  every press for itself, so Windows never received it. The focus now sits on
  the content below the title bar.

## [1.0.1] - 2026-12-17

The first run on Windows, and what it turned up.

### Added

- On Windows, the first time, the profiles of Windows Terminal are brought in:
  Windows PowerShell, Command Prompt, PowerShell 7, the WSL distros and any
  other with a command line, with its default as the default here. They are
  read from its `settings.json` (comments and all) and brought in once, so the
  ones you delete stay deleted. Hidden profiles and Azure Cloud Shell are left out.
- The app has an icon on Windows: in the file, the taskbar and the window.

### Changed

- On Windows there is one title bar, not two: the tabs sit in it with the
  minimize, maximize and close buttons at the right, as in Windows Terminal.
  The buttons are native to the window, so Windows still shows its snap layouts
  over the maximize button.
- The default shell on Windows is PowerShell, and a new profile has no
  arguments there (`-l` is for macOS and Linux shells).
- The website and README say Windows has now been run by a person.

### Fixed

- On Windows the app opened a console window behind it.
- On Windows a profile's program was ignored and PowerShell always started.

## [1.0.0] - 2026-12-17

The first stable release. macOS is what has been tested; Windows builds are
published too, but have not been run by a person yet.

### Added

- One-line installers served by the site: `install.sh` for macOS and `install.ps1` for Windows. They fetch the latest release, check it against `SHA256SUMS.txt` and install it, and can uninstall.
- A download page on the site, with the commands, the zips and the build steps.
- Thirteen classic themes next to the two of the app: **Dracula**, **One Dark**,
  **One Light**, **Catppuccin** (Mocha, Macchiato, Frappé, Latte), **Nord**,
  **Solarized** (Dark, Light), **Gruvbox** (Dark, Light) and **Tokyo Night**.
  They show in the gallery of Settings → Appearance by kind, light or dark,
  and can be edited and saved under your own name like any other. All of them
  are MIT licensed; the author of the one in use is named under the gallery,
  every project is credited in Settings → About, and the license notices are in
  `apps/desktop/crates/theme/THIRD_PARTY.md`. Where a published color would
  vanish into the scheme's own background (an ANSI black equal to it), a near
  one is used.
- Updates from inside the app. Settings → About has an Updates section: *Check
  for updates* (also in the Silentium menu and the menu of the title bar) asks
  GitHub for the latest release, and *Download and install* fetches the zip for
  your system, checks it against the release's `SHA256SUMS.txt`, replaces the
  app and restarts it, with the percent shown while it downloads. On macOS the
  old bundle is kept aside until the new one is in place and is put back if
  anything fails; on Windows the running `silentium.exe` is renamed and
  replaced, and the old one removed at the next start. A copy that is not an
  installed app (a `cargo run`) says it cannot replace itself.
- The app looks for an update when it starts. That is the only request it
  makes, to `api.github.com`, with nothing but the version in the user agent.
  *Check on start* in the same section turns it off (`check` under
  `[updates]` in `settings.toml`); a check you ask for still works.
- CI and releases on GitHub Actions. Every push and pull request checks the
  desktop app on macOS (formatting, Clippy without warnings, tests, building
  the bundle), that it compiles on Windows, and the website (versions, lint,
  types, build). Pushing a tag like `v1.0.0` builds the Apple silicon
  and Windows zips, writes `SHA256SUMS.txt` and publishes the release with
  these notes, after checking the tag, `Cargo.toml`, the package files and the
  changelog agree on the version. Run by hand it builds and publishes nothing.
- `bundle-macos.sh --zip` and `package-windows.sh` make the zips the updater
  looks for (`Silentium-<version>-<os>-<arch>.zip`).
- A new crate, `updater`, with the version comparison, the reading of the
  release, the download with its checksum and the installation, tested without
  the UI (and the macOS replacement against a real archive).

### Changed

- The settings screens follow the window. The sidebar runs the full height of
  the window at any size, the page is centered with a readable width instead of
  hugging the left, and in a window under 720 px the sidebar shrinks to icons
  and the page takes less padding.
- On Windows the window keeps the system's title bar (and its buttons) instead
  of drawing under it; macOS is unchanged.
- The privacy page, the website and the README say what is true now: there is
  one optional request, the update check, and releases are downloadable.
- Versions are 1.0.0 across the app, its crates, the packages and the site.

## [0.11.0] - 2026-12-16

### Added

- The macOS menu bar, next to the apple: **Silentium** (About Silentium,
  Settings… with `Cmd+,`, Services, Hide with `Cmd+H`, Hide Others with
  `Opt+Cmd+H`, Quit with `Cmd+Q`), **File** (New Tab, Close Tab), **Window**
  (Next Tab, Previous Tab) and **Help** (Documentation). Each item shows its
  key, and the menus are rebuilt when the language changes.
- A **Shortcuts** page in the settings lists every shortcut with its keys.
  Click one, press the new keys and it is changed and saved; `Esc` cancels, a
  button next to it puts the default back, and *Reset all* does it for every
  one. A shortcut needs `Cmd`, `Ctrl` or `Option` (or an F key), and keys
  another shortcut uses are refused. They are kept under `[keybindings]` in
  `settings.toml`, by the shortcut's id (`new_tab`, `close_tab`, `next_tab`,
  `prev_tab`, `settings`, `about`, `docs`, `hide`, `hide_others`, `quit`). A
  changed key replaces all the defaults of that shortcut (Next tab has two).
- Shortcuts for Settings, Hide, Hide Others and Quit, which had none. About
  and Documentation can be given one.

### Changed

- The desktop app is a Cargo workspace of eight crates in
  `apps/desktop/crates`: `storage`, `i18n`, `popup`, `assets`, `theme`,
  `settings`, `terminal` and `ui`, with the app (the root view, the title bar
  and the menu bar) on top. A crate only reaches the ones below it, so the
  compiler now refuses a widget that depends on the window, or a theme that
  depends on the settings. No behavior changes.
- The widgets of `ui` (switch, slider, stepper, dropdown) no longer know the
  root view: they work for any view that owns them.
- `theme` builds the look from a scheme and a few numbers (`Look::new(scheme,
  metrics)`) and no longer reads the settings; the settings turn their
  appearance into a look (`Appearance::look`). The config directory and safe
  writes moved to their own crate, `storage`.
- All the keys are bound in one file, `shortcuts.rs`, instead of `main.rs`.
- The website names this release and lists the menu bar and the shortcuts
  among what works; the README, its layout and the docs page are brought up
  to date. Run the checks of every crate with `cargo test --workspace`.

## [0.10.0] - 2026-12-06

### Added

- The length of the scrollback can be set: Settings → Profiles → Terminal →
  Scrollback steps through Off, 1,000, 2,000, 5,000, 10,000, 20,000, 50,000
  and 100,000 lines. A change applies to the open tabs at once. It is kept as
  `scrollback` under `[terminal]` in `settings.toml`; a value typed there above
  100,000 is brought down to 100,000.

### Changed

- The scrollback keeps 5,000 lines by default instead of 10,000. Each line
  takes memory for every column of the window, written to or not, so a tab
  with a full history now uses about 15 MB less in a 1100 px wide window. Set
  it back to 10,000 or more if you want the longer history.
- The website names this release, lists the adjustable scrollback and the
  window drag among what works, and the README and docs page are brought up to
  date.

### Fixed

- Dragging the window fast by the title bar no longer leaves it behind. The
  drag is now handed to macOS, as with a native title bar, so the window keeps
  up with the mouse.
- Moving the window to a display of another scale (a Retina screen and a 1x
  monitor) no longer draws everything in a small corner with the rest black.

## [0.9.0] - 2026-12-06

### Added

- The Profiles page can be edited. Besides the built-in profile, which runs
  your `$SHELL` as a login shell, add your own: the program it starts, its
  arguments, the directory it starts in (`~` works) and environment variables.
  Duplicate a profile, delete one of your own, and pick the default, which
  `Cmd+T` and `+` open. The chevron menu opens a new tab with any of them.
  Profiles are kept in `settings.toml`.
- An icon for each profile: Lucide glyphs for the general ideas (a server, a
  database) and 44 logos from [Devicon](https://devicon.dev) for shells,
  systems, languages and tools (bash, zsh, Ubuntu, Arch, Python, Rust, Docker,
  Kubernetes, AWS...), grouped in the picker.
- A color for each icon: Auto (the color of the logo's brand), the color of the
  text, one of 18 colors, or any hex value typed in. The picker shows every icon
  in the color chosen, and the card puts the icon on a wash of its color.
- A tab is named after the program its profile starts.

### Fixed

- A profile whose program cannot start (a typo, or a shell outside the `PATH`
  an app opened from the Finder gets) opens your own shell instead of closing
  the app.
- A profile written by hand in `settings.toml` without `builtin` is your own,
  not built in, so it can be deleted.

### Changed

- The website names this release, shows the Profiles page in a new feature,
  lists profiles among what works, answers how to start something other than
  your shell, and its build copies the Devicon logos from the app.

## [0.8.0] - 2026-12-06

### Added

- The Appearance page can be edited. Pick light, dark or follow the system
  (the window changes when the system does), choose the theme of each, and edit
  every color: background, text, cursor, selection and the 16 terminal colors,
  by typing a hex value. Changes show at once and are kept in
  `~/.config/silentium/settings.toml`.
- Save the colors you made as a theme (`themes/<name>.toml` in the same folder);
  it shows up in the theme lists. Discard edits, or delete a saved theme.
- Font family (any font installed, monospace ones listed first, each drawn in
  itself, with a search field), font size and line height, all applied to the
  terminal as you change them, with a live preview.
- Window opacity, so the terminal is see-through and shows what is behind it,
  with an optional blur, and the padding around the terminal.
- A language dropdown (English only for now) and "Restore defaults".
- Settings widgets: switch, stepper, slider, dropdown and text field. Long
  dropdowns have a search field and take Up, Down, Enter and Escape.

### Changed

- The app's colors are no longer fixed: every surface is derived from the theme
  in use, so a light theme gives a light window.
- The settings pages are laid out as rounded panels of rows, each setting with
  its control at the right. Mode and theme are picked from cards with a preview
  (System shows one window, half light and half dark); the one in use is ringed
  and checked.
- Dropdowns fade and slide in and out like the title bar menus.
- The chevron menu and the app menu now fade and slide in when they open, and
  fade out when they close, instead of appearing and vanishing at once.
- Tests are trimmed: the key tests are tables, the shell tests share their
  setup, and the icon test covers every icon the app draws.
- The website shows what the app does now: the hero names this release, a
  "Make it yours" feature shows the Appearance page, and the status lists,
  FAQ and docs page are brought up to date (the shell starts where the app was
  launched, profiles are the one thing still read-only).
- The website's Biome config is migrated to the Biome in use, so `pnpm lint`
  runs again, and what it found is fixed: sorted imports, and the `llms.txt`
  routes answer 404 instead of assuming the docs are there.

## [0.7.0] - 2026-12-05

### Added

- `Cmd`+click opens the link under the mouse in the browser: an `http(s)` address
  in the text (also when it wraps over several lines) or a hyperlink a program
  drew (OSC 8). Holding `Cmd` over a link underlines it and shows the pointing
  hand. It works even in programs that ask for the mouse.
- Tabs can be dragged to a new place: the tab follows the mouse, a faded one
  marks where it will land, and the others make room as it passes. The active
  tab stays the same tab. On macOS the window no longer moves by
  itself from the top of the content: it moves only when dragged from an empty
  part of the title bar, so a tab can be dragged.
- A tab is named after the program running in it (`vim`, `cargo`, `ssh`...) and
  goes back to the shell's name at the prompt. A title a program sets itself
  still wins while it is set.

## [0.6.0] - 2026-12-05

### Added

- A menu button at the right of the title bar. It opens a dropdown with Settings
  (shown in its own tab), Docs (opens the website's docs) and Update (shows the
  current version and opens the changelog).
- Tabs can now hold one of the app's own screens, not only a shell.
- The settings screen has a sidebar with three pages: Appearance (the font and
  colors in use), Profiles (the shell a new tab starts) and About (the app icon,
  version, system information, and links to the docs and the changelog). They
  only show values for now; editing them waits for the config file.
- A menu on the chevron next to `+`: New tab (the default profile) and Profile
  settings, which opens the Profiles page.
- Every string in the app now lives in `i18n`, one file per language. Only
  English exists for now.

### Changed

- The chevron menu opens right under the chevron instead of at the window's edge.
  It no longer lists every open tab.
- The terminal code is regrouped so each module holds only its own concern:
  terminal colors moved out of `theme`, shared icons and buttons into `ui`, and
  the keyboard, mouse, display and shell code into subfolders by topic. No
  behavior change.

## [0.5.0] - 2026-12-05

### Added

- Mouse reporting: programs that ask for the mouse (`vim` with `mouse=a`, `tmux`,
  `htop`) get clicks, drags, motion and the wheel, in the SGR, UTF-8 and legacy
  encodings. Hold `Shift` to select text instead.
- Window focus: the cursor is a hollow box while the terminal is not focused, and
  programs that enabled focus reporting (mode 1004) are told when focus comes and goes.
- `Option+Left` / `Option+Right` move by word and `Option+Backspace` / `Option+Delete`
  delete a word.
- An app icon, and `packages/brand`, a workspace package the app and the website
  share: the icon, plus a script that feeds the site the version (from `Cargo.toml`)
  and the changelog (from `CHANGELOG.md`). `pnpm check:versions` catches a version
  that drifted.
- A Changelog page on the website, built from `CHANGELOG.md`.

### Changed

- `Option` acts as Meta on macOS: `Option+b` and `Option+f` send `ESC b` and
  `ESC f`. It no longer composes characters such as `å`; dead keys still compose.
  This is a constant for now and becomes a setting with the config file.
- External links on the website open in a new tab.
- The website is formatted with Prettier, and the version on the page comes from
  `Cargo.toml` instead of being written in several places.

## [0.4.0] - 2026-12-04

### Added

- `clear` and `Ctrl+L` now wipe the scrollback too. The app builds a terminfo entry
  from the system's `xterm-256color` (with `infocmp` and `tic`), caches it and points
  the shell at it, so the cleared screen no longer lingers above the prompt.

### Changed

- The grid is drawn by one custom GPUI element instead of one `div` per run: a quad
  per background run and a shaped line per text run. Glyphs are snapped to the cell
  grid so a fallback font cannot push a row out of line, and wide characters get a
  run of their own.
- New shells start in the directory the app was launched from. Opened from the Dock,
  Spotlight or Finder, where that directory is `/`, they start in the home directory.
- Lucide icons come from the `lucide-static-svg` crate through a typed `Icon` enum,
  replacing the SVG files in `assets/icons` and the `rust-embed` dependency.

## [0.3.0] - 2026-12-04

### Added

- Project website in `apps/website` (Next.js and Fumadocs): landing page, a docs
  section that is a placeholder for now, and the Privacy Policy and Terms of Use
  pages. Silentium collects no data and the policy says so.
- FAQ on the landing page behaves as an accordion, with the first question open.

## [0.2.0] - 2026-12-03

### Added

- Tabs: open with `+` or `Cmd+T`, close with `×` or `Cmd+W`, switch by clicking or
  with `Ctrl+Tab` / `Ctrl+Shift+Tab` / `Cmd+Shift+]` / `Cmd+Shift+[`. Closing the
  last tab quits.
- Tab overflow handling: tabs shrink to a minimum width, then the strip scrolls
  horizontally (mouse wheel included) and keeps the active tab in view. The chevron
  opens a list of every tab.
- Tab titles follow the title the shell sets, falling back to the shell's name.
- Lucide icons for the interface, with a hover background and a white icon on hover.
- Input method support: dead keys and accents (`´` + `a` gives `á`), `Option`
  compositions on macOS, and the pending accent drawn at the cursor while composing.
- Blinking cursor. It stays solid while typing, and steady when a program asks for it.
- Unit tests for key mapping, color resolution, tab selection and asset loading.
- `CHANGELOG.md`, and a versioning policy in the README.

### Changed

- New shells start in the home directory instead of the directory the app was
  launched from.
- Text typing now goes through the input method; the terminal itself only handles
  control keys, arrows, and `Ctrl`/`Alt` combinations.
- The terminal code is split by responsibility into `backend`, `input` and
  `display`, and the title bar into `tabs`, `menu` and `icons`.
- Tests moved out of the source files into a `tests.rs` next to each of them.

### Fixed

- Accented characters could not be typed: dead keys were sent to the shell as a
  literal accent and the input method never ran.
- The "Last login" banner printed on every new shell.
- ANSI black was the same color as the window background, so programs that draw
  with it (the `fastfetch` color bar) showed an invisible block.

## [0.1.0] - 2026-12-02

### Added

- Terminal window that runs the user's `$SHELL` in a PTY, with the grid kept by
  `alacritty_terminal` and drawn with GPUI.
- 16-color, 256-color and true color output; bold, italic, underline, inverse and
  wide characters.
- Keyboard input: printable text, `Ctrl`+letter, arrows (including application cursor
  mode), Home/End, PageUp/PageDown, Delete and Shift+Tab.
- Scrollback with the mouse wheel and a draggable scrollbar; in full-screen programs
  the wheel sends arrow keys.
- Mouse selection (drag, double-click for a word, triple-click for a line), copy and
  paste with `Cmd+C` / `Cmd+V`, and bracketed paste.
- Bundled OpenMono Nerd font and a solid graphite theme.
- pnpm workspace with `apps/desktop` and `apps/website`.
- Dual license, MIT OR Apache-2.0.

[Unreleased]: https://github.com/viincnt/Silentium/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/viincnt/Silentium/compare/v1.0.3...v1.1.0
[1.0.3]: https://github.com/viincnt/Silentium/compare/v1.0.2...v1.0.3
[1.0.2]: https://github.com/viincnt/Silentium/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/viincnt/Silentium/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/viincnt/Silentium/compare/v0.11.0...v1.0.0
[0.11.0]: https://github.com/viincnt/Silentium/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/viincnt/Silentium/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/viincnt/Silentium/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/viincnt/Silentium/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/viincnt/Silentium/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/viincnt/Silentium/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/viincnt/Silentium/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/viincnt/Silentium/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/viincnt/Silentium/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/viincnt/Silentium/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/viincnt/Silentium/releases/tag/v0.1.0
