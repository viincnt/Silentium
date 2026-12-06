import { ArrowRightIcon } from "@phosphor-icons/react/ssr";
import type { ReactNode } from "react";
import { version } from "@/generated/brand";
import { Streaks } from "../_components/streaks";
import { TerminalWindow, type TermLine } from "../_components/terminal";
import {
  Button,
  Container,
  delay,
  h1,
  SmartLink,
  Swatches,
} from "../_components/ui";
import { changelog, releaseHeadline } from "../_lib/content";

const ok = "font-bold text-term-green";

const heroLines: TermLine[] = [
  { cmd: "cargo run --release" },
  {
    out: (
      <>
        <b className={ok}>{"   Compiling"}</b> silentium v{version}
      </>
    ),
  },
  {
    out: (
      <>
        <b className={ok}>{"    Finished"}</b> release profile [optimized] in
        18.42s
      </>
    ),
  },
  { cmd: "echo $SHELL" },
  { out: "/bin/zsh" },
  { cmd: "printf 'café → true color\\n'" },
  {
    out: (
      <>
        café → <span className="text-rust-soft">true color</span>
      </>
    ),
  },
  { cmd: "palette" },
  { out: <Swatches /> },
];

const session: [string, ReactNode][] = [
  ["Shell", "/bin/zsh"],
  ["Grid", "120 × 32"],
  ["Renderer", "GPUI · Metal"],
  ["Theme", "Silentium Dark"],
  ["Font", "OpenMono Nerd · 14"],
  ["Input", "IME · dead keys"],
];

/** The floating "inspector" card over the window, desktop only. */
function SessionCard() {
  return (
    <div
      className="absolute right-11 bottom-11 hidden w-[268px] rounded-[14px] bg-white/90 p-3.5 text-[12.5px] shadow-float backdrop-blur-md min-[900px]:block"
      data-ui
    >
      <div className="flex items-center gap-2 border-b border-line pb-2.5 font-medium">
        <span className="size-[7px] rounded-full bg-ok shadow-[0_0_0_3px_rgb(76_175_106/0.18)]" />
        <span>Session</span>
        <span className="ml-auto font-normal text-mute">tab 1 of 2</span>
      </div>
      <dl className="grid gap-[7px] py-[11px]">
        {session.map(([k, v]) => (
          <div key={k} className="flex justify-between">
            <dt className="text-mute">{k}</dt>
            <dd className="font-mono text-[11.5px]">{v}</dd>
          </div>
        ))}
      </dl>
      <div className="flex justify-between border-t border-line pt-2.5 pb-2 text-mute">
        <span>Colors</span>
        <span className="bg-linear-to-r from-rust-soft via-ochre to-iris bg-clip-text font-semibold text-transparent">
          True color
        </span>
      </div>
      <Swatches layout="fill" />
    </div>
  );
}

export function Hero() {
  return (
    <section className="relative overflow-hidden">
      <Streaks variant="hero" />
      <Container className="relative pt-16 sm:pt-24">
        <SmartLink
          href={changelog}
          className="hero-in group inline-flex h-[30px] items-center gap-[9px] rounded-lg bg-white pr-[11px] pl-1 text-[13px] shadow-card transition-shadow hover:shadow-[0_0_0_1px_rgb(22_22_20/0.14),0_4px_14px_-6px_rgb(22_22_20/0.2)]"
          style={delay(0)}
        >
          <span className="inline-grid h-[22px] place-items-center rounded-[5px] bg-rust px-[7px] font-mono text-[11px] font-bold text-white">
            v{version}
          </span>
          {releaseHeadline}
          <ArrowRightIcon
            size={12}
            weight="bold"
            className="text-mute transition-transform duration-300 ease-out-expo group-hover:translate-x-0.5"
          />
        </SmartLink>
        {/* .line / .line-in: masked line-by-line reveal (landing.css). */}
        <h1 className={`${h1} mt-7 max-w-[760px]`}>
          <span className="line">
            <span className="line-in" style={delay(1)}>
              A terminal that stays
            </span>
          </span>
          <span className="line">
            <span className="line-in" style={delay(2)}>
              out of the way.
            </span>
          </span>
        </h1>
        <p
          className="hero-in mt-5 max-w-[520px] text-[1.0625rem] leading-7 text-mute sm:text-lg"
          style={delay(4)}
        >
          Your own shell, drawn on the GPU. Written in Rust, rendered with GPUI,
          quiet by design.
        </p>
        <div className="hero-in mt-8 flex flex-wrap gap-2.5" style={delay(5)}>
          <Button href="#install" primary>
            Build from source
          </Button>
          <Button href="/docs">Read the docs</Button>
        </div>

        <div
          className="hero-in relative mt-16 rounded-t-[20px] bg-linear-to-b from-white/55 to-white/15 px-7 pt-7 shadow-[inset_0_0_0_1px_rgb(255_255_255/0.7),0_0_0_1px_var(--color-line)] backdrop-blur-[6px] sm:mt-20 sm:px-11 sm:pt-11"
          style={delay(7)}
        >
          <TerminalWindow
            tabs={["zsh", "nvim"]}
            className="max-w-[760px] rounded-b-none shadow-window"
            label="A Silentium window running cargo, echo $SHELL and a true-color printf"
            lines={heroLines}
          />
          <SessionCard />
        </div>
      </Container>
    </section>
  );
}
