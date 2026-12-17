import { CopyButton } from "./copy-button";
import { delay, TrafficLights } from "./ui";

/** Lines tagged with their number, which is a stable key for static text. */
const numbered = (code: string) => code.split("\n").map((l, n) => ({ n, l }));

export function CodeWindow({
  code,
  title,
  step = 3,
}: {
  code: string;
  title: string;
  step?: number;
}) {
  return (
    <div
      className="self-start overflow-hidden rounded-[14px] bg-term shadow-[0_0_0_1px_rgb(0_0_0/0.5),0_30px_60px_-30px_rgb(30_20_10/0.45)]"
      data-reveal
      style={delay(step)}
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
