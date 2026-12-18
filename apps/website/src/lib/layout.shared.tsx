import type { BaseLayoutProps } from "fumadocs-ui/layouts/shared";
import { appName, gitConfig } from "./shared";

export function baseOptions(): BaseLayoutProps {
  return {
    nav: {
      title: (
        <>
          {/* eslint-disable-next-line @next/next/no-img-element -- a 2 KB static SVG, nothing to optimize */}
          <img
            src="/icon.svg"
            alt=""
            width={28}
            height={28}
            className="-mx-0.5 size-7 select-none"
            draggable={false}
            aria-hidden
          />
          {appName}
        </>
      ),
    },
    githubUrl: `https://github.com/${gitConfig.user}/${gitConfig.repo}`,
  };
}
