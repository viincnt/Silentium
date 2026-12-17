import {
  ArrowRightIcon,
  ArrowUpRightIcon,
  GithubLogoIcon,
  PlusIcon,
} from "@phosphor-icons/react/ssr";
import Link from "next/link";
import type { ComponentProps, CSSProperties, ReactNode } from "react";
import { cn } from "@/lib/cn";
import { ansiHex } from "./theme";

/** Stagger index for entrance motion, read by landing.css as `--d`. */
export const delay = (n: number) => ({ "--d": n }) as CSSProperties;

export const h1 =
  "text-[clamp(2.6rem,6.2vw,4.25rem)] leading-[1.04] font-[420] tracking-[-0.04em]";
export const h2 =
  "text-[clamp(2rem,4.4vw,2.85rem)] leading-[1.08] font-[420] tracking-[-0.032em] text-balance";

const isExternal = (href: string) => href.startsWith("http");

/**
 * Internal routes go through next/link, anchors stay plain, and external URLs
 * open in a new tab.
 */
export function SmartLink({
  href,
  ...props
}: ComponentProps<"a"> & { href: string }) {
  if (isExternal(href)) {
    return (
      <a href={href} target="_blank" rel="noopener noreferrer" {...props} />
    );
  }
  return href.startsWith("#") ? (
    <a href={href} {...props} />
  ) : (
    <Link href={href} {...props} />
  );
}

export function Container({
  children,
  className,
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("mx-auto w-full max-w-[1120px] px-6", className)}>
      {children}
    </div>
  );
}

export function Eyebrow({ children }: { children: ReactNode }) {
  return (
    <p
      className="mb-5 inline-flex items-center gap-2.5 font-mono text-[11.5px] tracking-[0.16em] text-mute uppercase before:size-1.5 before:rounded-[1.5px] before:bg-rust before:content-['']"
      data-reveal
    >
      {children}
    </p>
  );
}

export function H2({
  children,
  className,
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <h2 className={cn(h2, "max-w-2xl", className)} data-reveal style={delay(1)}>
      {children}
    </h2>
  );
}

const buttonBase =
  "group inline-flex h-10 items-center gap-2 rounded-[9px] px-4 text-sm font-medium whitespace-nowrap transition-[background-color,box-shadow,transform] duration-200 ease-out-expo active:scale-[0.97]";
const buttonKind = {
  primary:
    "bg-ink text-white shadow-[inset_0_1px_0_rgb(255_255_255/0.14),0_1px_2px_rgb(0_0_0/0.2),0_6px_16px_-8px_rgb(0_0_0/0.45)] hover:bg-black",
  ghost:
    "bg-white text-ink shadow-[0_1px_2px_rgb(22_22_20/0.06)] ring-1 ring-line-strong hover:ring-ink/25",
};

export function Button({
  href,
  children,
  primary = false,
  small = false,
  arrow = false,
}: {
  href: string;
  children: ReactNode;
  primary?: boolean;
  small?: boolean;
  arrow?: boolean;
}) {
  const external = isExternal(href);
  return (
    <SmartLink
      href={href}
      className={cn(
        buttonBase,
        buttonKind[primary ? "primary" : "ghost"],
        small && "h-[34px] rounded-lg px-[13px] text-[13.5px]",
      )}
    >
      {primary && external ? (
        <GithubLogoIcon size={16} weight="fill" aria-hidden />
      ) : null}
      <span>{children}</span>
      {arrow ? (
        <span
          className="inline-grid opacity-60 transition duration-300 ease-out-expo group-hover:translate-x-0.5 group-hover:opacity-100"
          aria-hidden
        >
          {external ? (
            <ArrowUpRightIcon size={14} weight="bold" />
          ) : (
            <ArrowRightIcon size={14} weight="bold" />
          )}
        </span>
      ) : null}
    </SmartLink>
  );
}

export function TextLink({
  href,
  children,
}: {
  href: string;
  children: ReactNode;
}) {
  return (
    <SmartLink
      href={href}
      className="mt-[18px] inline-flex items-center gap-1.5 border-b border-line-strong pb-0.5 text-sm transition-all duration-300 ease-out-expo hover:gap-[9px] hover:border-ink"
    >
      {children}
      <ArrowRightIcon size={13} weight="bold" aria-hidden />
    </SmartLink>
  );
}

export function Kbd({ children }: { children: ReactNode }) {
  return (
    <kbd className="inline-grid h-6 min-w-6 place-items-center rounded-md bg-white px-1.5 font-sans text-[11.5px] font-medium text-ink shadow-[inset_0_-1.5px_0_rgb(22_22_20/0.1),0_0_0_1px_var(--color-line-strong)]">
      {children}
    </kbd>
  );
}

export function Chip({ children, ok }: { children: ReactNode; ok?: boolean }) {
  return (
    <span className="inline-flex h-7 items-center gap-[7px] rounded-[7px] bg-[#f6f5f3] px-2.5 text-[12.5px] ring-1 ring-line ring-inset">
      {children}
      {ok ? <span className="size-1.5 rounded-full bg-ok" /> : null}
    </span>
  );
}

/** The app icon. Its artwork sits inside a margin, so it is drawn oversized. */
export function Logo() {
  return (
    // eslint-disable-next-line @next/next/no-img-element -- a 2 KB static SVG, nothing to optimize
    <img
      src="/icon.svg"
      alt=""
      width={32}
      height={32}
      className="-mx-1 size-8 select-none"
      draggable={false}
      aria-hidden
    />
  );
}

const swatchLayout = {
  /** Fixed squares, inline with terminal text. */
  inline: ["inline-grid gap-[3px] align-middle", "size-3 rounded-[3px]"],
  /** Squares that stretch to fill their box. */
  fill: [
    "grid w-full gap-[3px]",
    "aspect-square rounded-[3px] ring-1 ring-black/10 ring-inset",
  ],
  /** A thin strip. */
  bar: ["grid gap-0.5", "h-3.5 rounded-[2px] ring-1 ring-black/5 ring-inset"],
} as const;

/** The 16 ANSI colours, straight from the app's theme. */
export function Swatches({
  layout = "inline",
}: {
  layout?: keyof typeof swatchLayout;
}) {
  const [wrap, cell] = swatchLayout[layout];
  return (
    <span className={cn("grid-cols-16", wrap)}>
      {Array.from({ length: 16 }, (_, i) => (
        <i
          key={ansiHex(i)}
          className={cn("block", cell)}
          style={{ background: ansiHex(i) }}
        />
      ))}
    </span>
  );
}

/** A tiny dark tab bar, echoing the app's own. */
export function MiniTabs({ tabs = ["zsh", "nvim", "cargo"] }) {
  return (
    <div className="flex items-center gap-1 rounded-[9px] bg-term p-[5px] font-mono text-[11.5px] text-term-mute">
      {tabs.map((t, i) => (
        <span
          key={t}
          className={cn(
            "max-w-24 flex-1 rounded-[5px] px-2.5 py-[5px]",
            i === 0 && "bg-term-raised text-term-fg",
          )}
        >
          {t}
        </span>
      ))}
      <span className="ml-auto grid size-[22px] place-items-center">
        <PlusIcon size={11} weight="bold" />
      </span>
    </div>
  );
}

export function TrafficLights() {
  return (
    <span className="flex gap-2" aria-hidden>
      <i className="size-3 rounded-full bg-[#ff5f57]" />
      <i className="size-3 rounded-full bg-[#febc2e]" />
      <i className="size-3 rounded-full bg-[#28c840]" />
    </span>
  );
}
