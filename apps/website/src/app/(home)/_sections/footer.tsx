import { ArrowUpRightIcon } from "@phosphor-icons/react/ssr";
import { Streaks } from "../_components/streaks";
import { Container, Logo, SmartLink } from "../_components/ui";
import { footerColumns } from "../_lib/content";

function Credit() {
  return (
    <SmartLink
      href="https://viincnt.com/"
      className="group inline-flex items-center gap-[5px] text-mute"
    >
      Engineered by{" "}
      <span className="bg-linear-to-r from-rust to-rust bg-[length:0%_1px] bg-[position:0_100%] bg-no-repeat font-medium text-ink transition-[background-size] duration-300 ease-out-expo group-hover:bg-[length:100%_1px]">
        Vincent
      </span>
      <ArrowUpRightIcon
        size={12}
        weight="bold"
        className="text-rust transition-transform duration-300 ease-out-expo group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
      />
    </SmartLink>
  );
}

export function Footer() {
  return (
    <footer className="relative overflow-hidden border-t border-line text-sm">
      <Container className="pt-20">
        <div className="grid gap-10 sm:grid-cols-[1.4fr_repeat(3,1fr)]">
          <div className="flex flex-col items-start gap-4">
            <span className="flex items-center gap-2.5 font-semibold">
              <Logo />
              Silentium
            </span>
            <p className="max-w-[240px] leading-6 text-mute">
              A terminal emulator in Rust. MIT or Apache-2.0.
            </p>
            <Credit />
          </div>
          {footerColumns.map((c) => (
            <div key={c.title}>
              <h3 className="font-medium">{c.title}</h3>
              <span
                className="mt-1.5 block h-0.5 w-7"
                style={{ background: c.tone }}
              />
              <ul className="mt-5 space-y-2.5 text-mute">
                {c.links.map(([label, href]) => (
                  <li key={label}>
                    <SmartLink
                      href={href}
                      className="transition-colors hover:text-ink"
                    >
                      {label}
                    </SmartLink>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
        {/* .wordmark: pressed into the paper with a text-shadow (landing.css). */}
        <p
          className="wordmark mt-[72px] pb-[150px] text-center text-[clamp(4.5rem,19vw,15rem)] leading-[0.85] font-medium tracking-[-0.06em] text-paper select-none"
          aria-hidden
        >
          Silentium
        </p>
      </Container>
      <Streaks variant="foot" />
    </footer>
  );
}
