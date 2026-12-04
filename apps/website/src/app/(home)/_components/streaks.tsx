import { cn } from "@/lib/cn";

/**
 * Coloured light behind fluted glass. Purely decorative; the light, glass and
 * placement masks live in landing.css because they are gradients, masks and
 * keyframes rather than layout.
 */
export function Streaks({ variant }: { variant: "hero" | "panel" | "foot" }) {
  return (
    <div
      className={cn(
        "streaks pointer-events-none absolute isolate overflow-hidden",
        `streaks--${variant}`,
      )}
      aria-hidden
    >
      <div className="streaks-light absolute -inset-[30%]" />
      <div className="streaks-glass absolute inset-0" />
    </div>
  );
}
