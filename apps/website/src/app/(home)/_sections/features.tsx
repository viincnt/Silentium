import { CheckIcon } from "@phosphor-icons/react/ssr";
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import { Container, delay, H2, Kbd, MiniTabs } from "../_components/ui";
import { extras } from "../_lib/content";

function Feature({
  title,
  body,
  d,
  children,
}: {
  title: string;
  body: string;
  d: number;
  children: ReactNode;
}) {
  return (
    <div className="group" data-reveal style={delay(d)}>
      <div className="relative grid aspect-[4/3] place-items-center overflow-hidden rounded-2xl bg-panel p-[26px] transition-colors duration-300 group-hover:bg-panel-hover">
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
        <Kbd>⌥</Kbd>
        <Kbd>e</Kbd>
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
          No plugins to install and nothing to configure around it. The parts
          you touch a thousand times a day, made to feel right.
        </p>

        <div className="mt-14 grid gap-5 md:grid-cols-3">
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
            body="Dead keys and accents go through the system input method, with the pending accent drawn at the cursor. Option works as Meta, so word movement just works."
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
