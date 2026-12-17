import { PlusIcon } from "@phosphor-icons/react/ssr";
import { Container, delay, Eyebrow, H2 } from "../_components/ui";
import { faqs } from "../_lib/content";

export function Faq() {
  return (
    <section className="pt-4 pb-28">
      <Container className="grid gap-12 lg:grid-cols-[1fr_1.4fr]">
        <div>
          <Eyebrow>FAQ</Eyebrow>
          <H2>Straight answers.</H2>
        </div>
        <div
          className="border-t border-line-strong"
          data-reveal
          style={delay(2)}
        >
          {faqs.map(([q, a], i) => (
            // name="faq" makes it an exclusive accordion (opening one closes the rest).
            // .faq-item: smooth open/close via ::details-content (landing.css).
            <details
              key={q}
              name="faq"
              open={i === 0}
              className="faq-item group border-b border-line-strong"
            >
              <summary className="flex cursor-pointer list-none items-center justify-between gap-4 py-5 text-[15.5px] select-none [&::-webkit-details-marker]:hidden">
                {q}
                <span
                  className="inline-grid size-[26px] flex-none place-items-center rounded-[7px] bg-white text-mute ring-1 ring-line-strong transition duration-500 ease-out-expo group-hover:text-ink group-open:rotate-[135deg] group-open:bg-ink group-open:text-white group-open:ring-0"
                  aria-hidden
                >
                  <PlusIcon size={12} weight="bold" />
                </span>
              </summary>
              <p className="pb-5 leading-7 text-mute">{a}</p>
            </details>
          ))}
        </div>
      </Container>
    </section>
  );
}
