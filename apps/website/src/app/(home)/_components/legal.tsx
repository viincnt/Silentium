import type { ReactNode } from "react";
import { Footer } from "../_sections/footer";
import { Header } from "../_sections/header";
import { Motion } from "./motion";
import { Container, Eyebrow, h1 } from "./ui";

/** Shared shell for the legal pages: site header and footer around a readable column. */
export function LegalPage({
  eyebrow,
  title,
  updated,
  lead,
  children,
}: {
  eyebrow: string;
  title: string;
  updated: string;
  lead: string;
  children: ReactNode;
}) {
  return (
    <div className="landing flex-1">
      <Motion />
      <Header />
      <main>
        <Container className="max-w-[760px] pt-20 pb-28">
          <Eyebrow>{eyebrow}</Eyebrow>
          <h1 className={h1}>{title}</h1>
          <p className="mt-5 text-lg leading-8 text-mute">{lead}</p>
          <p className="mt-4 font-mono text-xs tracking-[0.04em] text-mute">
            Last updated {updated}
          </p>
          <div className="mt-14 space-y-12 border-t border-line pt-12">
            {children}
          </div>
        </Container>
      </main>
      <Footer />
    </div>
  );
}

export function Section({
  title,
  children,
}: {
  title: string;
  children: ReactNode;
}) {
  return (
    <section>
      <h2 className="text-xl font-[520] tracking-[-0.02em]">{title}</h2>
      <div className="mt-4 space-y-4 leading-7 text-mute [&_a]:text-ink [&_a]:underline [&_a]:decoration-line-strong [&_a]:underline-offset-4 [&_a:hover]:decoration-rust [&_code]:rounded [&_code]:bg-black/5 [&_code]:px-1.5 [&_code]:py-0.5 [&_code]:font-mono [&_code]:text-[0.9em] [&_strong]:font-medium [&_strong]:text-ink">
        {children}
      </div>
    </section>
  );
}

export function List({ children }: { children: ReactNode }) {
  return (
    <ul className="space-y-2 pl-5 [&>li]:list-disc [&>li]:marker:text-rust">
      {children}
    </ul>
  );
}
