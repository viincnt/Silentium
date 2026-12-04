"use client";

import { useEffect } from "react";

/**
 * Motion layer for the landing page:
 * - `[data-reveal]` elements rise in once as they enter the viewport;
 * - `.spot` cards get a soft light that follows the pointer.
 * Content is visible without it: the `js` class set before paint hides
 * revealed elements, and the inline guard removes it if this never runs.
 */
export function Motion() {
  useEffect(() => {
    document.documentElement.classList.add("js", "motion");

    const reveal = document.querySelectorAll<HTMLElement>("[data-reveal]");
    const reduce = window.matchMedia(
      "(prefers-reduced-motion: reduce)",
    ).matches;
    let io: IntersectionObserver | undefined;

    if (reduce || !("IntersectionObserver" in window)) {
      for (const el of reveal) el.classList.add("is-in");
    } else {
      io = new IntersectionObserver(
        (entries) => {
          for (const entry of entries) {
            if (!entry.isIntersecting) continue;
            entry.target.classList.add("is-in");
            io?.unobserve(entry.target);
          }
        },
        { rootMargin: "0px 0px -8% 0px", threshold: 0.01 },
      );
      for (const el of reveal) io.observe(el);
    }

    const onMove = (e: PointerEvent) => {
      const card = (e.target as Element | null)?.closest<HTMLElement>(".spot");
      if (!card) return;
      const r = card.getBoundingClientRect();
      card.style.setProperty("--mx", `${e.clientX - r.left}px`);
      card.style.setProperty("--my", `${e.clientY - r.top}px`);
    };
    window.addEventListener("pointermove", onMove, { passive: true });

    return () => {
      io?.disconnect();
      window.removeEventListener("pointermove", onMove);
    };
  }, []);

  return null;
}
