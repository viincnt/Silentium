import { CopyButton } from "../_components/copy-button";
import {
  Container,
  delay,
  Eyebrow,
  H2,
  Kbd,
  TrafficLights,
} from "../_components/ui";
import { installScript, shortcuts } from "../_lib/content";

/** Lines tagged with their number, which is a stable key for static text. */
const numbered = (code: string) => code.split("\n").map((l, n) => ({ n, l }));

function CodeWindow({ code, title }: { code: string; title: string }) {
  return (
    <div
      className="self-start overflow-hidden rounded-[14px] bg-term shadow-[0_0_0_1px_rgb(0_0_0/0.5),0_30px_60px_-30px_rgb(30_20_10/0.45)]"
      data-reveal
      style={delay(3)}
    >
      <div className="flex h-[42px] items-center gap-3.5 border-b border-term-line pr-2 pl-3.5">
        <TrafficLights />
        <span className="flex-1 text-center text-xs text-term-mute">
          {title}
        </span>
        <CopyButton text={code} />
      </div>
      <pre className="m-0 overflow-x-auto px-[22px] pt-5 pb-6 font-mono text-[13px] leading-[1.85] text-term-fg">
        {numbered(code).map(({ n, l }) => (
          <span
            key={n}
            className={l.startsWith("#") ? "text-[#6b707a]" : undefined}
          >
            {l}
            {"\n"}
          </span>
        ))}
      </pre>
    </div>
  );
}

export function Install() {
  return (
    <section id="install" className="scroll-mt-16 py-28">
      <Container className="grid gap-12 lg:grid-cols-[1fr_1.15fr] lg:gap-20">
        <div>
          <Eyebrow>Install</Eyebrow>
          <H2>Build it from source.</H2>
          <p className="mt-5 leading-7 text-mute" data-reveal style={delay(2)}>
            There are no binaries yet. You need Rust (stable), Node.js with
            pnpm, and on macOS, Xcode with the Metal toolchain.
          </p>
          <ul
            className="mt-10 border-t border-line"
            data-reveal
            style={delay(3)}
          >
            {shortcuts.map((s) => (
              <li
                key={s.label}
                className="flex items-center justify-between border-b border-line py-3 text-sm text-mute"
              >
                <span>{s.label}</span>
                <span className="flex items-center gap-1">
                  {s.keys.map((k) =>
                    k === "/" ? (
                      <span key={k} className="px-0.5">
                        /
                      </span>
                    ) : (
                      <Kbd key={k}>{k}</Kbd>
                    ),
                  )}
                </span>
              </li>
            ))}
          </ul>
        </div>
        <CodeWindow code={installScript} title="zsh — ~/Developer" />
      </Container>
    </section>
  );
}
