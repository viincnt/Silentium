import type { Metadata } from "next";
import { Fragment, type ReactNode } from "react";
import { changelogSource } from "@/generated/brand";
import { formatDate, parseChangelog } from "@/lib/changelog";
import { LegalPage, List, Section } from "../_components/legal";
import { repo } from "../_lib/content";

export const metadata: Metadata = {
  title: "Changelog · Silentium",
  description: "Every Silentium release and what changed in it.",
};

/** The changelog's inline markup: `code`, **bold** and [links](url). */
function inline(text: string): ReactNode[] {
  return text
    .split(/(`[^`]+`|\*\*[^*]+\*\*|\[[^\]]+\]\([^)]+\))/)
    .map((part, i) => {
      const key = `${i}-${part}`;
      if (part.startsWith("`"))
        return <code key={key}>{part.slice(1, -1)}</code>;
      if (part.startsWith("**")) {
        return <strong key={key}>{part.slice(2, -2)}</strong>;
      }
      const link = part.match(/^\[([^\]]+)\]\(([^)]+)\)$/);
      if (link) {
        return (
          <a key={key} href={link[2]} target="_blank" rel="noopener noreferrer">
            {link[1]}
          </a>
        );
      }
      return <Fragment key={key}>{part}</Fragment>;
    });
}

export default function ChangelogPage() {
  const releases = parseChangelog(changelogSource);
  const latest = releases[0];

  return (
    <LegalPage
      eyebrow="Changelog"
      title="What changed"
      lead="Every release, newest first. The same file lives in the repository."
      updated={latest ? formatDate(latest.date) : "never"}
    >
      {releases.map((r) => (
        <Section
          key={r.version}
          title={`v${r.version} · ${formatDate(r.date)}`}
        >
          {r.groups.map((g) => (
            <div key={g.title}>
              <h3 className="mb-3 font-mono text-xs tracking-[0.06em] text-ink uppercase">
                {g.title}
              </h3>
              <List>
                {g.items.map((item) => (
                  <li key={item}>{inline(item)}</li>
                ))}
              </List>
            </div>
          ))}
          {r.url ? (
            <p>
              <a href={r.url} target="_blank" rel="noopener noreferrer">
                Full diff on GitHub
              </a>
            </p>
          ) : null}
        </Section>
      ))}
      <p className="text-sm text-mute">
        Source:{" "}
        <a
          className="text-ink underline decoration-line-strong underline-offset-4"
          href={`${repo}/blob/main/CHANGELOG.md`}
          target="_blank"
          rel="noopener noreferrer"
        >
          CHANGELOG.md
        </a>
      </p>
    </LegalPage>
  );
}
