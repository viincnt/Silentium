import { CheckIcon } from "@phosphor-icons/react/ssr";
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import { Container, delay, H2, Kbd, MiniTabs } from "../_components/ui";
import { extras } from "../_lib/content";

function Feature({
  title,
  body,
  d,
  wide,
  children,
}: {
  title: string;
  body: string;
  d: number;
  /** Both columns, at the height of the others. */
  wide?: boolean;
  children: ReactNode;
}) {
  return (
    <div
      className={cn("group", wide && "md:col-span-2")}
      data-reveal
      style={delay(d)}
    >
      <div
        className={cn(
          "relative grid aspect-[4/3] place-items-center overflow-hidden rounded-2xl bg-panel p-[26px] transition-colors duration-300 group-hover:bg-panel-hover",
          wide && "md:aspect-[8/3]",
        )}
      >
        {children}
      </div>
      <h3 className="mt-5 text-base font-medium tracking-[-0.01em]">{title}</h3>
      <p className="mt-1.5 text-[14.5px] leading-[1.65] text-mute">{body}</p>
    </div>
  );
}

/** The white card floating on each feature's stage. */
function Mock({
  children,
  className,
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <div
      className={cn(
        "relative w-full rounded-xl bg-white p-3.5 shadow-card transition-transform duration-500 ease-out-expo group-hover:-translate-y-[3px]",
        className,
      )}
    >
      {children}
    </div>
  );
}

function TabsMock() {
  return (
    <Mock>
      <MiniTabs />
      <div className="grid gap-2 px-1 pt-3.5 pb-0.5">
        {["62%", "40%", "74%"].map((w) => (
          <i
            key={w}
            className="h-[7px] rounded bg-[#ecebe8]"
            style={{ width: w }}
          />
        ))}
      </div>
    </Mock>
  );
}

function ComposeMock() {
  return (
    <Mock className="grid justify-items-center gap-3.5 px-3.5 py-[22px]">
      <div className="flex items-center gap-1.5">
        <Kbd>´</Kbd>
        <span className="px-1 text-mute">then</span>
        <Kbd>e</Kbd>
      </div>
      <div className="font-mono text-lg">
        caf
        <span className="inline-block border-b-2 border-rust px-px text-rust">
          ´
        </span>
        <span className="mx-2 text-mute">→</span> café
      </div>
    </Mock>
  );
}

function SelectionMock() {
  return (
    <Mock className="font-mono text-xs leading-6">
      <div className="text-mute">~ % git log --oneline</div>
      <div>
        <span className="text-ochre">842b2e8</span>{" "}
        <span className="rounded-[2px] bg-iris/15">
          feat: tabs, icons and IME
        </span>
      </div>
      <div>
        <span className="text-ochre">4221c14</span> chore: initial commit
      </div>
      <span className="absolute right-2.5 -bottom-3 inline-flex items-center gap-[5px] rounded-[7px] bg-ink px-[9px] py-1 font-sans text-[11.5px] text-white shadow-[0_6px_16px_-6px_rgb(0_0_0/0.4)]">
        <CheckIcon size={11} weight="bold" /> Copied
      </span>
    </Mock>
  );
}

/** The app's own colors, so the mock looks like the Appearance page. */
const scheme = {
  light: { bg: "#f6f6f4", line: "#c9cac8" },
  dark: { bg: "#1e2024", line: "#4a4e55" },
};

/** One window drawn in a scheme, or split down the middle for System. */
function ModeCard({
  mode,
  selected,
}: {
  mode: "light" | "dark" | "system";
  selected?: boolean;
}) {
  const half = (s: (typeof scheme)["light"]) => (
    <div className="h-full grid gap-[3px] p-1.5" style={{ background: s.bg }}>
      <i
        className="h-[3px] w-3/5 rounded-full"
        style={{ background: s.line }}
      />
      <i
        className="h-[3px] w-4/5 rounded-full"
        style={{ background: s.line }}
      />
    </div>
  );
  return (
    <div
      className={cn(
        "flex-1 rounded-lg bg-white p-[3px] ring-1 ring-line",
        selected && "ring-2 ring-[#61afef]",
      )}
    >
      <div className="flex h-9 overflow-hidden rounded-[5px]">
        {mode === "system" ? (
          // One window: drawn light, with its right half drawn again dark.
          <div className="relative w-full">
            {half(scheme.light)}
            <div className="absolute inset-0 [clip-path:inset(0_0_0_50%)]">
              {half(scheme.dark)}
            </div>
          </div>
        ) : (
          <div className="w-full">{half(scheme[mode])}</div>
        )}
      </div>
      <div className="pt-1 text-center text-[10.5px] capitalize text-mute">
        {mode}
      </div>
    </div>
  );
}

function AppearanceMock() {
  return (
    <Mock className="grid gap-3">
      <div className="flex gap-2">
        <ModeCard mode="system" selected />
        <ModeCard mode="light" />
        <ModeCard mode="dark" />
      </div>
      <div className="flex items-center justify-between rounded-lg px-1 text-[12px]">
        <span className="text-mute">Font</span>
        <span className="font-mono">OpenMono Nerd · 14</span>
      </div>
      <div className="flex items-center gap-2.5 px-1 text-[12px]">
        <span className="text-mute">Opacity</span>
        <span className="relative h-1 flex-1 rounded-full bg-[#ecebe8]">
          <span className="absolute inset-y-0 left-0 w-[85%] rounded-full bg-[#61afef]" />
        </span>
        <span className="font-mono text-mute">85%</span>
      </div>
    </Mock>
  );
}

/**
 * A Devicon logo in one color, the way the app draws it: the SVG (copied to
 * `public/devicon` by the brand sync) is only a mask.
 */
function Logo({ name, color }: { name: string; color: string }) {
  return (
    <span
      aria-hidden
      className="block size-4 [mask-position:center] [mask-repeat:no-repeat] [mask-size:contain]"
      style={{
        backgroundColor: color,
        maskImage: `url(/devicon/${name}.svg)`,
      }}
    />
  );
}

/** The colors of their brands, as the app's "Auto" gives them. */
const profiles = [
  {
    name: "zsh",
    path: "/bin/zsh",
    logo: "zsh",
    color: "#161614",
    default: true,
  },
  {
    name: "Ubuntu VM",
    path: "ssh dev@ubuntu",
    logo: "ubuntu",
    color: "#e95420",
  },
  { name: "Python", path: "python3", logo: "python", color: "#3776ab" },
];

const picker = [
  ["bash", "#4eaa25"],
  ["apple", "#161614"],
  ["archlinux", "#1793d1"],
  ["rust", "#dea584"],
  ["go", "#00add8"],
  ["nodejs", "#5fa04e"],
  ["docker", "#1d91e6"],
  ["kubernetes", "#326ce5"],
  ["git", "#f34f29"],
  ["neovim", "#5fb950"],
  ["postgresql", "#4169e1"],
  ["amazonwebservices", "#ff9900"],
];

const swatches = [
  "#ef4444",
  "#f97316",
  "#eab308",
  "#22c55e",
  "#14b8a6",
  "#0ea5e9",
  "#6366f1",
  "#a855f7",
  "#ec4899",
];

function ProfilesMock() {
  return (
    <div className="grid w-full max-w-[720px] gap-4 md:grid-cols-[1fr_auto]">
      <Mock className="grid gap-1.5 p-2.5">
        {profiles.map((p) => (
          <div
            key={p.name}
            className="flex items-center gap-2.5 rounded-lg px-2 py-1.5 ring-1 ring-line"
          >
            <span
              className="grid size-7 place-items-center rounded-md"
              style={{ background: `${p.color}1f` }}
            >
              <Logo name={p.logo} color={p.color} />
            </span>
            <span className="grid leading-tight">
              <span className="flex items-center gap-1.5 text-[12.5px] font-medium">
                {p.name}
                {p.default && (
                  <span className="rounded bg-[#ecebe8] px-1 text-[9.5px] font-normal tracking-wide text-mute">
                    DEFAULT
                  </span>
                )}
              </span>
              <span className="font-mono text-[10.5px] text-mute">
                {p.path}
              </span>
            </span>
          </div>
        ))}
      </Mock>
      <Mock className="hidden content-start gap-2.5 md:grid md:w-[214px]">
        <div className="text-[11px] text-mute">Color</div>
        <div className="flex gap-1">
          {swatches.map((c) => (
            <i
              key={c}
              className="size-3.5 rounded-full"
              style={{ background: c }}
            />
          ))}
        </div>
        <div className="text-[11px] text-mute">Icon</div>
        <div className="grid grid-cols-6 gap-1">
          {picker.map(([name, color]) => (
            <span
              key={name}
              className="grid size-7 place-items-center rounded-md ring-1 ring-line"
            >
              <Logo name={name} color={color} />
            </span>
          ))}
        </div>
      </Mock>
    </div>
  );
}

export function Features() {
  return (
    <section id="features" className="scroll-mt-16 py-28">
      <Container>
        <H2>The basics, done properly.</H2>
        <p
          className="mt-5 max-w-xl leading-7 text-mute"
          data-reveal
          style={delay(2)}
        >
          No plugins to install. The parts you touch a thousand times a day,
          made to feel right. The look and the shells are yours to choose.
        </p>

        <div className="mt-14 grid gap-5 md:grid-cols-2">
          <Feature
            d={2}
            title="Tabs that keep up"
            body="Open with ⌘T, close with ⌘W, drag to reorder. They shrink, then scroll, and a chevron opens the new-tab menu."
          >
            <TabsMock />
          </Feature>
          <Feature
            d={3}
            title="Input that respects your language"
            body="Dead keys (the ´ key, then a letter) go through the system input method, with the pending accent drawn at the cursor. Option works as Meta, so word movement just works."
          >
            <ComposeMock />
          </Feature>
          <Feature
            d={4}
            title="Selection and clipboard"
            body="Drag, double-click a word, triple-click a line. Bracketed paste keeps multi-line pastes safe."
          >
            <SelectionMock />
          </Feature>
          <Feature
            d={5}
            title="Make it yours"
            body="Light, dark or the system's mode, a theme for each, every color editable and saved as your own theme. Any installed font, and a window you can see through."
          >
            <AppearanceMock />
          </Feature>
          <Feature
            d={6}
            wide
            title="A profile for every shell"
            body="Each profile starts its own program, with its arguments, directory and environment variables. Give it the logo of a shell, a system, a language or a tool, in the color of its brand or one of your own, and open it from the chevron menu."
          >
            <ProfilesMock />
          </Feature>
        </div>

        <dl className="mt-16 grid gap-x-8 gap-y-10 sm:grid-cols-2 lg:grid-cols-4">
          {extras.map((x, i) => (
            <div
              key={x.title}
              className="border-t border-line-strong pt-5 transition-colors duration-300 hover:border-rust"
              data-reveal
              style={delay(i + 2)}
            >
              <dt className="flex items-center gap-2 text-[15px] font-medium">
                <x.icon
                  size={16}
                  weight="bold"
                  className="text-rust"
                  aria-hidden
                />
                {x.title}
              </dt>
              <dd className="mt-2 text-[14.5px] leading-6 text-mute">
                {x.body}
              </dd>
            </div>
          ))}
        </dl>
      </Container>
    </section>
  );
}
