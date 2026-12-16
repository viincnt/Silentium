// Copy and links for the landing page, kept apart from the markup.
import {
  AppWindowIcon,
  CursorTextIcon,
  EyeSlashIcon,
  FloppyDiskIcon,
  GearSixIcon,
  GitBranchIcon,
  KeyboardIcon,
  ScalesIcon,
  ScrollIcon,
  TextAaIcon,
} from "@phosphor-icons/react/ssr";
import { version } from "@/generated/brand";
import { gitConfig } from "@/lib/shared";

export const repo = `https://github.com/${gitConfig.user}/${gitConfig.repo}`;
/** The changelog page on this site; its source is `CHANGELOG.md`. */
export const changelog = "/changelog";
/** What the release in the hero badge brought, in a few words. */
export const releaseHeadline = "A menu bar, and shortcuts you can change";

export const works = [
  "Runs your default shell in a PTY",
  "vim and fastfetch draw correctly",
  "Tabs you can reorder, named after what runs in them",
  "Scrollback, selection, clipboard, Cmd+click on links",
  "Scrollback length you set, from off to 100,000 lines",
  "Custom GPU grid for heavy output",
  "Opens in the directory you launched it from",
  "Drag the window by the title bar, across displays",
  "The macOS menu bar: About, Settings, Hide, Quit and more",
  "Keyboard shortcuts you can rebind in Settings → Shortcuts",
  "Profiles: their own program, arguments, directory and variables",
  "A logo for each profile, in its brand's color or your own",
  "Light, dark or follow the system, with a theme for each",
  "Edit every color and save it as your own theme",
  "Any installed font, its size and line height, with a live preview",
  "A see-through window with blur, and padding around the terminal",
  "Settings kept in ~/.config/silentium/settings.toml",
  "Dead keys, accents and IME",
  "Mouse reporting, Option as Meta, focus events",
  "True color and the 256-color palette",
  "Bundled OpenMono Nerd font",
];

export const notYet = [
  "New tabs do not start in the directory of the current one yet",
  "Classic themes (Dracula, One Dark, Catppuccin...) are not bundled yet",
  "Option is always Meta; making it a setting is still to come",
  "Linux and Windows builds are untested",
];

export const principles = [
  {
    icon: EyeSlashIcon,
    title: "No telemetry",
    body: "No analytics and no network code anywhere in the terminal.",
  },
  {
    icon: GearSixIcon,
    title: "Your config applies",
    body: "zsh, fish or bash start exactly as they do everywhere else.",
  },
  {
    icon: ScalesIcon,
    title: "MIT or Apache-2.0",
    body: "Dual-licensed, at your option. Fork it, ship it, change it.",
  },
  {
    icon: GitBranchIcon,
    title: "Built in the open",
    body: "Every change lands in the repo and every release in the changelog.",
  },
];

export const extras = [
  {
    icon: ScrollIcon,
    title: "Scrollback",
    body: "Wheel, trackpad or a draggable scrollbar. Keeps 5,000 lines by default, or as many as you set. In vim or less the wheel sends arrow keys.",
  },
  {
    icon: CursorTextIcon,
    title: "A cursor that behaves",
    body: "Blinks when idle, stays solid while you type, honors programs asking for a steady one.",
  },
  {
    icon: TextAaIcon,
    title: "Bundled font",
    body: "OpenMono Nerd ships inside the app, so there is nothing to install.",
  },
  {
    icon: AppWindowIcon,
    title: "A real menu bar",
    body: "About, Settings, Hide and Quit sit next to the apple, with their keys, like any Mac app.",
  },
  {
    icon: KeyboardIcon,
    title: "Shortcuts that are yours",
    body: "Settings → Shortcuts lists every key. Click one, press the new keys, and it is saved. Reset one or all.",
  },
  {
    icon: FloppyDiskIcon,
    title: "Kept between runs",
    body: "Every change is saved as you make it, in settings.toml. Your own themes sit next to it, one file each.",
  },
];

export const faqs: [question: string, answer: string][] = [
  [
    "Can I use it every day?",
    `Not yet. Version ${version} handles basic work, but it is a foundation rather than a daily driver. The status section above is what is missing.`,
  ],
  [
    "Can I change the theme and the font?",
    "Yes. Settings → Appearance picks light, dark or the system's mode, a theme for each, every color, any installed font, its size and line height, and how see-through the window is. It all applies as you change it and is saved for next time.",
  ],
  [
    "Can I start something other than my shell?",
    "Yes. Settings → Profiles adds a profile for any program (fish, an ssh session, a REPL) with its own arguments, directory and environment variables, and a logo to tell it apart. The default one opens with ⌘T; the others are in the chevron menu next to +.",
  ],
  [
    "Can I change the keyboard shortcuts?",
    "Yes. Settings → Shortcuts lists them: click one, press the new keys and it is saved. A shortcut needs ⌘, ⌃ or ⌥, and keys another shortcut uses are refused. Reset puts the default back.",
  ],
  [
    "Which platforms does it run on?",
    "Only macOS has been run. The stack is cross-platform, but Linux and Windows builds have not been tested.",
  ],
  [
    "Does it ship its own shell?",
    "No. It opens whatever $SHELL points to, so your zsh, fish or bash config applies as usual.",
  ],
  [
    "Is there a download?",
    "Not yet. For now you build it from source, which takes Rust and, on macOS, the Metal toolchain.",
  ],
  [
    "Does it collect telemetry?",
    "No. There is no analytics and no network code in the terminal.",
  ],
  [
    "What is the license?",
    "MIT or Apache-2.0, at your option. The bundled font and icons keep their own licenses.",
  ],
];

export const installScript = `# one-time setup on macOS
xcodebuild -downloadComponent MetalToolchain
brew install pnpm

# get the code
git clone ${repo}.git
cd ${gitConfig.repo} && pnpm install

# run it
pnpm dev:desktop
# or an optimized build
pnpm build:desktop`;

export const shortcuts: { label: string; keys: string[] }[] = [
  { label: "New tab", keys: ["⌘", "T"] },
  { label: "Close tab", keys: ["⌘", "W"] },
  { label: "Next tab", keys: ["⌃", "Tab"] },
  { label: "Settings", keys: ["⌘", ","] },
  { label: "Copy and paste", keys: ["⌘", "C", "/", "V"] },
];

export const navLinks = [
  { label: "Features", href: "/#features" },
  { label: "How it works", href: "/#how" },
  { label: "Status", href: "/#status" },
  { label: "Docs", href: "/docs" },
];

export const footerColumns = [
  {
    title: "Product",
    tone: "var(--color-rust)",
    links: [
      ["Features", "/#features"],
      ["How it works", "/#how"],
      ["Status", "/#status"],
      ["Install", "/#install"],
    ],
  },
  {
    title: "Resources",
    tone: "var(--color-ochre)",
    links: [
      ["Docs", "/docs"],
      ["Changelog", changelog],
      ["GitHub", repo],
      ["Issues", `${repo}/issues`],
    ],
  },
  {
    title: "Legal",
    tone: "var(--color-iris)",
    links: [
      ["Privacy Policy", "/privacy"],
      ["Terms of Use", "/terms"],
    ],
  },
];
