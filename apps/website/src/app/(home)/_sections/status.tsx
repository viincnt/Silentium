import type { Icon } from "@phosphor-icons/react";
import { CheckIcon, CircleDashedIcon } from "@phosphor-icons/react/ssr";
import { version } from "@/generated/brand";
import { Container, h2 } from "../_components/ui";
import {
  notYetSummary,
  principles,
  statusPage,
  worksSummary,
} from "../_lib/content";

function StatusList({
  title,
  items,
  icon: Glyph,
  tone,
}: {
  title: string;
  items: string[];
  icon: Icon;
  tone: string;
}) {
  return (
    <div>
      <h3 className="flex items-center gap-2.5 font-medium">
        <span
          className="size-2 rounded-full"
          style={{ background: tone, boxShadow: `0 0 0 4px ${tone}29` }}
        />
        {title}
      </h3>
      <ul className="mt-5 space-y-2.5 text-[14.5px] leading-6 text-white/70">
        {items.map((w) => (
          <li key={w} className="flex gap-3">
            <Glyph
              size={16}
              weight="bold"
              className="mt-1 shrink-0"
              style={{ color: tone }}
              aria-hidden
            />
            {w}
          </li>
        ))}
      </ul>
    </div>
  );
}

export function Status() {
  return (
    <section id="status" className="scroll-mt-16 pb-28">
      <Container>
        <div
          className="relative overflow-hidden rounded-3xl bg-[#151514] px-7 py-12 text-white md:px-14 md:py-14"
          data-reveal
        >
          {/* Faint grid fading out from the top right, plus a rust glow. */}
          <div className="dark-grid absolute inset-0" aria-hidden />
          <div
            className="pointer-events-none absolute -top-[180px] -right-[120px] h-[420px] w-[520px] rounded-full bg-[radial-gradient(closest-side,rgb(232_103_75/0.22),transparent)]"
            aria-hidden
          />
          <div className="relative">
            <h2 className={`${h2} text-white`}>Honest about where it is.</h2>
            <p className="mt-5 max-w-xl leading-7 text-white/60">
              Version {version} is a stable release, run on macOS and on
              Windows. The short version is below; every detail is on the{" "}
              <a
                href={statusPage}
                className="text-white underline decoration-white/30 underline-offset-4 hover:decoration-white"
              >
                status page
              </a>
              .
            </p>

            <div className="mt-10 grid gap-10 md:grid-cols-[1.5fr_1fr]">
              <StatusList
                title="Works today"
                items={worksSummary}
                icon={CheckIcon}
                tone="#8fb573"
              />
              <StatusList
                title="Not yet"
                items={notYetSummary}
                icon={CircleDashedIcon}
                tone="#e8674b"
              />
            </div>

            <div className="mt-12 grid gap-8 border-t border-white/10 pt-10 sm:grid-cols-2 lg:grid-cols-4">
              {principles.map((p) => (
                <div key={p.title}>
                  <span
                    className="inline-grid size-9 place-items-center rounded-[9px] bg-white/5 text-white/80 ring-1 ring-white/10 ring-inset"
                    aria-hidden
                  >
                    <p.icon size={17} />
                  </span>
                  <h4 className="mt-4 font-medium">{p.title}</h4>
                  <p className="mt-1.5 text-sm leading-6 text-white/55">
                    {p.body}
                  </p>
                </div>
              ))}
            </div>
          </div>
        </div>
      </Container>
    </section>
  );
}
