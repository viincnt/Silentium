// Copy and links for the landing page, kept apart from the markup.
import {
  EyeSlashIcon,
  GearSixIcon,
  GitBranchIcon,
  ScalesIcon,
} from "@phosphor-icons/react/ssr";
import { version } from "@/generated/brand";
import { gitConfig } from "@/lib/shared";

export const repo = `https://github.com/${gitConfig.user}/${gitConfig.repo}`;
/** The changelog page on this site; its source is `CHANGELOG.md`. */
export const changelog = "/changelog";
/** What the release in the hero badge brought, in a few words. */
export const releaseHeadline =
  "Five more languages, the full docs and Windows shortcuts";

/** The page with everything that works and what does not, in the docs. */
export const statusPage = "/docs/project/status";

/** The short version of the status, for the landing page. */
export const worksSummary = [
  "Your own shell in tabs and profiles, with vim, less and fastfetch drawing right",
  "A GPU grid for heavy output, true color and any installed font",
  "Normal mode: move, search, follow links and copy with the keys of vi and Vimium",
  "Themes, shortcuts and a see-through window, all changed in Settings",
  "Updates from inside the app, signed and checked before they replace it",
];

export const notYetSummary = [
  "Linux has no build",
  "The macOS app is not notarized yet",
  "Windows is newer than macOS, so expect rough edges there",
];

export const principles = [
  {
    icon: EyeSlashIcon,
    title: "No telemetry",
    body: "No analytics and no tracking. The one request the app makes is the update check, and you can turn it off.",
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

export const faqs: [question: string, answer: string][] = [
  [
    "Can I use it every day?",
    `Version ${version} is a stable release (1.0.0 was the first). It runs your shell, tabs, profiles, themes and shortcuts on macOS, which is used every day, and on Windows, which is newer. The status page in the docs lists what works and what is still missing.`,
  ],
  [
    "What can I change?",
    "Settings → Appearance picks light, dark or the system's mode, a theme for each, every color, any installed font, its size and line height, and how see-through the window is. Settings → Profiles adds a profile for any program (fish, an ssh session, a REPL) with its own arguments, directory, variables and logo; the default opens with ⌘T and the others are in the chevron menu. Settings → Shortcuts rebinds any key: click one, press the new keys, and it is saved. Everything applies as you change it.",
  ],
  [
    "How do I install it, and how does it update?",
    "Run the one-line command on the download page (macOS or Windows), or take the zip of a release from GitHub: each has a zip per system and a checksum file. The macOS app is not notarized, so the first time, right-click it and choose Open. After that, Settings → About looks for a newer release (when the app starts, unless you turn that off), fetches the zip, checks that the release is signed with the key built into the app, checks the zip against its SHA-256 and replaces the app. You can also build it from source.",
  ],
  [
    "Which platforms does it run on?",
    "macOS and Windows both run it. macOS is the one used every day; Windows had its first test with 1.0.1, so expect some rough edges there. There is no Linux build.",
  ],
  [
    "Does it collect telemetry, and what is the license?",
    "There is no analytics and no tracking. The app asks GitHub for the latest release when it starts, sending only its version, and Settings → About turns that off. The code is MIT or Apache-2.0, at your option; the bundled font and icons keep their own licenses. It opens whatever $SHELL points to, so your zsh, fish or bash config applies as usual.",
  ],
];

/** Where the installers are served from: this site's own `public/`. */
export const siteUrl = "https://usesilentium.vercel.app";

export const installCommands = {
  macos: `curl -fsSL ${siteUrl}/install.sh | sh`,
  windows: `irm ${siteUrl}/install.ps1 | iex`,
  macosUninstall: `curl -fsSL ${siteUrl}/install.sh | sh -s -- --uninstall`,
  windowsUninstall: `$env:SILENTIUM_UNINSTALL = '1'; irm ${siteUrl}/install.ps1 | iex`,
};

/** Building from source, for the download page. */
export const buildScript = `xcodebuild -downloadComponent MetalToolchain
brew install pnpm
git clone ${repo}.git
cd ${gitConfig.repo} && pnpm install
pnpm dev:desktop`;

export const navLinks = [
  { label: "Features", href: "/#features" },
  { label: "Status", href: "/#status" },
  { label: "Download", href: "/download" },
  { label: "Docs", href: "/docs" },
];

export const footerColumns = [
  {
    title: "Product",
    tone: "var(--color-rust)",
    links: [
      ["Features", "/#features"],
      ["Status", "/docs/project/status"],
      ["Download", "/download"],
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
