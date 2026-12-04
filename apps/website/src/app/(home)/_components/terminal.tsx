"use client";

import { type ReactNode, useEffect, useRef, useState } from "react";
import { cn } from "@/lib/cn";
import { TrafficLights } from "./ui";

export type TermLine = { cmd: string } | { out: ReactNode };

const PROMPT = (
  <>
    <span className="text-term-green">~</span>{" "}
    <span className="text-term-mute">%</span>{" "}
  </>
);

// The app's own tab-bar glyphs (apps/desktop/assets/icons).
const Icon = ({ d }: { d: string[] }) => (
  <svg
    viewBox="0 0 24 24"
    width="14"
    height="14"
    fill="none"
    stroke="currentColor"
    strokeWidth="2"
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden
  >
    {d.map((p) => (
      <path key={p} d={p} />
    ))}
  </svg>
);
const X = ["M18 6 6 18", "m6 6 12 12"];
const PLUS = ["M5 12h14", "M12 5v14"];
const CHEVRON = ["m6 9 6 6 6-6"];

function Cursor({ blink }: { blink?: boolean }) {
  return (
    <span
      className={cn(
        "inline-block h-[1.15em] w-[0.6em] bg-term-fg align-[-0.22em]",
        blink &&
          "animate-blink [animation-delay:600ms] motion-reduce:animate-none",
      )}
    />
  );
}

/**
 * A Silentium window drawn in HTML with the app's real palette and metrics.
 * With `play`, it types its commands once it scrolls into view.
 */
export function TerminalWindow({
  lines,
  tabs = ["zsh"],
  play = false,
  className,
  label,
}: {
  lines: TermLine[];
  tabs?: string[];
  play?: boolean;
  className?: string;
  label: string;
}) {
  const ref = useRef<HTMLDivElement>(null);
  // null: everything shown (server render, reduced motion, finished).
  const [pos, setPos] = useState<{ line: number; ch: number } | null>(null);

  useEffect(() => {
    if (!play || window.matchMedia("(prefers-reduced-motion: reduce)").matches)
      return;
    const el = ref.current;
    if (!el) return;
    if (el.getBoundingClientRect().top < window.innerHeight * 0.9) return;

    setPos({ line: 0, ch: 0 });
    let timer: ReturnType<typeof setTimeout>;
    let line = 0;
    let ch = 0;

    const step = () => {
      const current = lines[line];
      if (!current) {
        setPos(null);
        return;
      }
      if ("cmd" in current && ch < current.cmd.length) {
        ch += 1;
        setPos({ line, ch });
        timer = setTimeout(step, 22 + Math.random() * 38);
        return;
      }
      const pause = "cmd" in current ? 320 : 70;
      line += 1;
      ch = 0;
      setPos({ line, ch });
      timer = setTimeout(step, pause);
    };

    const io = new IntersectionObserver(
      ([entry]) => {
        if (!entry?.isIntersecting) return;
        io.disconnect();
        timer = setTimeout(step, 400);
      },
      { threshold: 0.35 },
    );
    io.observe(el);
    return () => {
      io.disconnect();
      clearTimeout(timer);
    };
  }, [play, lines]);

  const visible = pos ? lines.slice(0, pos.line + 1) : lines;
  const done = pos === null || pos.line >= lines.length;

  return (
    <div
      ref={ref}
      className={cn(
        "overflow-hidden rounded-xl bg-term font-mono text-term-fg",
        className,
      )}
      data-ui
      role="img"
      aria-label={label}
    >
      <div className="flex h-10 items-center gap-3.5 border-b border-term-line pr-2.5 pl-3.5 text-term-mute">
        <TrafficLights />
        <span className="flex min-w-0 flex-1 items-center gap-1 overflow-hidden">
          {tabs.map((t, i) => (
            <span
              key={t}
              className={cn(
                "flex h-7 min-w-24 items-center justify-between gap-2.5 rounded-md pr-2 pl-3 text-[12.5px]",
                i === 0 && "bg-term-raised text-term-fg",
              )}
            >
              <span>{t}</span>
              <Icon d={X} />
            </span>
          ))}
          <span className="grid size-6 place-items-center">
            <Icon d={PLUS} />
          </span>
        </span>
        <span className="grid size-6 place-items-center">
          <Icon d={CHEVRON} />
        </span>
      </div>
      <pre
        className="m-0 overflow-x-auto px-5 pt-[18px] pb-[26px] text-[13.5px] leading-6 whitespace-pre [&_b]:font-bold"
        style={{ minHeight: `calc(${lines.length + 1} * 24px + 44px)` }}
      >
        {visible.map((l, i) => {
          const partial = pos && i === pos.line;
          if ("cmd" in l) {
            const text = partial ? l.cmd.slice(0, pos.ch) : l.cmd;
            return (
              // biome-ignore lint/suspicious/noArrayIndexKey: static script, never reordered
              <span key={i}>
                {PROMPT}
                {text}
                {partial ? <Cursor /> : null}
                {"\n"}
              </span>
            );
          }
          if (partial) return null;
          return (
            // biome-ignore lint/suspicious/noArrayIndexKey: static script, never reordered
            <span key={i}>
              {l.out}
              {"\n"}
            </span>
          );
        })}
        {done ? (
          <span>
            {PROMPT}
            <Cursor blink />
          </span>
        ) : null}
      </pre>
    </div>
  );
}
