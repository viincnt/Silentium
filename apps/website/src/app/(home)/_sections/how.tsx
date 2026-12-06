import type { Icon } from "@phosphor-icons/react";
import {
  AppWindowIcon,
  ArrowRightIcon,
  BracketsCurlyIcon,
  CpuIcon,
  TerminalWindowIcon,
} from "@phosphor-icons/react/ssr";
import type { ReactNode } from "react";
import { Streaks } from "../_components/streaks";
import { indexed } from "../_components/theme";
import {
  Chip,
  Container,
  delay,
  H2,
  Kbd,
  MiniTabs,
  Swatches,
  TextLink,
} from "../_components/ui";

const hex = (c: number) => `#${c.toString(16).padStart(6, "0")}`;
const cube = Array.from({ length: 36 }, (_, i) => hex(indexed(16 + i * 6)));
const grays = Array.from({ length: 24 }, (_, i) => hex(indexed(232 + i)));
const rainbow =
  "linear-gradient(90deg,#ff3b30,#ff9500,#ffcc00,#34c759,#00c7be,#007aff,#5856d6,#af52de,#ff2d55)";

function FlowCard({
  icon: Glyph,
  title,
  children,
  d,
}: {
  icon: Icon;
  title: string;
  children: ReactNode;
  d: number;
}) {
  return (
    <div className="relative" data-reveal style={delay(d)}>
      {/* A little folder tab, so each step reads as one card in a stack. */}
      <span
        className="relative ml-4 grid h-[22px] w-[30px] place-items-center rounded-t-[7px] bg-white text-mute shadow-[0_-1px_0_var(--color-line),1px_0_0_var(--color-line),-1px_0_0_var(--color-line)]"
        aria-hidden
      >
        <Glyph size={13} weight="bold" />
      </span>
      <div className="relative rounded-xl rounded-tl-none bg-white p-[18px] shadow-card">
        <h3 className="mb-3.5 text-[15px] font-medium">{title}</h3>
        {children}
      </div>
    </div>
  );
}

const Note = ({ children }: { children: ReactNode }) => (
  <p className="mt-3 text-[13px] text-mute">{children}</p>
);

function Ramp({ colors }: { colors: string[] }) {
  return (
    <span className="flex h-3.5 overflow-hidden rounded-[3px]">
      {colors.map((c, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: fixed palette
        <i key={i} className="flex-1" style={{ background: c }} />
      ))}
    </span>
  );
}

function PaletteRow({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  return (
    <div className="grid grid-cols-[38px_minmax(0,1fr)] items-center gap-2.5 font-mono text-[11px] text-mute">
      <span>{label}</span>
      {children}
    </div>
  );
}

function Shortcut({ keys, label }: { keys: string[]; label: string }) {
  return (
    <span className="flex items-center gap-1.5">
      {keys.map((k) => (
        <Kbd key={k}>{k}</Kbd>
      ))}{" "}
      {label}
    </span>
  );
}

export function How() {
  return (
    <section id="how" className="scroll-mt-16 pt-36 pb-28">
      <Container>
        <H2>From keypress to pixel, in three short hops.</H2>
        <div data-reveal style={delay(2)}>
          <TextLink href="/docs">Read the architecture</TextLink>
        </div>

        <div
          className="relative mt-14 overflow-hidden rounded-[22px] bg-panel px-5 py-14"
          data-reveal
          style={delay(2)}
        >
          <Streaks variant="panel" />
          <div className="relative mx-auto grid max-w-[540px] grid-cols-[minmax(0,1fr)] gap-[34px] before:absolute before:inset-y-5 before:left-[31px] before:w-px before:bg-ink/15 before:content-[''] sm:before:left-1/2">
            <FlowCard
              icon={TerminalWindowIcon}
              title="Your shell, in a real PTY"
              d={0}
            >
              <div className="flex flex-wrap gap-2">
                <Chip ok>zsh</Chip>
                <Chip ok>fish</Chip>
                <Chip ok>bash</Chip>
                <Chip>
                  <span className="font-mono">$SHELL</span>
                </Chip>
              </div>
              <Note>
                Started where you launched the app (or your home), resized with
                the window.
              </Note>
            </FlowCard>

            <FlowCard
              icon={BracketsCurlyIcon}
              title="Escape sequences, parsed"
              d={1}
            >
              <div className="flex min-w-0 items-center gap-2.5 rounded-[9px] bg-[#f6f5f3] px-3 py-2.5 font-mono text-xs ring-1 ring-line ring-inset">
                <span className="truncate text-mute">
                  \x1b[38;2;232;103;75mtrue color\x1b[0m
                </span>
                <span
                  className="grid size-[22px] flex-none place-items-center rounded-md bg-ink text-white"
                  aria-hidden
                >
                  <ArrowRightIcon size={12} weight="bold" />
                </span>
                <span className="shrink-0 text-rust">true color</span>
              </div>
              <div className="mt-3 flex flex-wrap gap-2">
                {[
                  "CSI",
                  "SGR",
                  "OSC",
                  "Bracketed paste",
                  "alacritty_terminal",
                ].map((c) => (
                  <Chip key={c}>{c}</Chip>
                ))}
              </div>
            </FlowCard>

            <FlowCard icon={CpuIcon} title="Drawn on the GPU" d={2}>
              <div className="grid gap-2.5">
                <PaletteRow label="16">
                  <Swatches layout="bar" />
                </PaletteRow>
                <PaletteRow label="256">
                  <Ramp colors={cube} />
                </PaletteRow>
                <PaletteRow label="RGB">
                  <span
                    className="h-3.5 rounded-[3px]"
                    style={{ background: rainbow }}
                  />
                </PaletteRow>
                <PaletteRow label="Gray">
                  <Ramp colors={grays} />
                </PaletteRow>
              </div>
              <Note>Bold, italic, underline, inverse and wide characters.</Note>
            </FlowCard>

            <FlowCard
              icon={AppWindowIcon}
              title="A window that feels native"
              d={3}
            >
              <MiniTabs />
              <div className="mt-3 flex flex-wrap items-center gap-x-5 gap-y-2 text-[12.5px] text-mute">
                <Shortcut keys={["⌘", "T"]} label="new" />
                <Shortcut keys={["⌘", "W"]} label="close" />
                <Shortcut keys={["⌃", "Tab"]} label="next" />
              </div>
            </FlowCard>
          </div>
        </div>
      </Container>
    </section>
  );
}
