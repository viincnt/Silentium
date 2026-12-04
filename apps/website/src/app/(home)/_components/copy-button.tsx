"use client";

import { CheckIcon, CopyIcon } from "@phosphor-icons/react";
import { useState } from "react";

export function CopyButton({
  text,
  label = "Copy commands",
}: {
  text: string;
  label?: string;
}) {
  const [done, setDone] = useState(false);

  return (
    <button
      type="button"
      className="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-[7px] px-2.5 text-xs text-term-mute transition duration-200 ease-out-expo hover:bg-white/[0.07] hover:text-white active:scale-95 data-[done]:text-term-green"
      data-done={done || undefined}
      aria-label={done ? "Copied" : label}
      onClick={async () => {
        try {
          await navigator.clipboard.writeText(text);
          setDone(true);
          setTimeout(() => setDone(false), 1600);
        } catch {
          // Clipboard refused (insecure context); the text stays selectable.
        }
      }}
    >
      <span className="inline-grid" aria-hidden>
        {done ? <CheckIcon size={16} weight="bold" /> : <CopyIcon size={16} />}
      </span>
      <span>{done ? "Copied" : "Copy"}</span>
    </button>
  );
}
