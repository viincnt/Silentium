/** Reads CHANGELOG.md (Keep a Changelog format) into releases. */

export type Release = {
  version: string;
  /** ISO date, as written in the changelog. */
  date: string;
  /** The compare (or release) link from the reference list at the bottom. */
  url?: string;
  groups: { title: string; items: string[] }[];
};

export function parseChangelog(source: string): Release[] {
  const urls = new Map<string, string>();
  for (const m of source.matchAll(/^\[([^\]]+)\]:\s*(\S+)\s*$/gm)) {
    urls.set(m[1], m[2]);
  }

  const releases: Release[] = [];
  let release: Release | undefined;
  let group: Release["groups"][number] | undefined;

  for (const line of source.split("\n")) {
    const head = line.match(/^## \[([^\]]+)\](?:\s+-\s+(\S+))?/);
    if (head) {
      // "Unreleased" has no date: it is not a release yet.
      release = head[2]
        ? {
            version: head[1],
            date: head[2],
            url: urls.get(head[1]),
            groups: [],
          }
        : undefined;
      group = undefined;
      if (release) releases.push(release);
      continue;
    }
    if (!release) continue;

    const title = line.match(/^### (.+)/);
    if (title) {
      group = { title: title[1].trim(), items: [] };
      release.groups.push(group);
    } else if (group && line.startsWith("- ")) {
      group.items.push(line.slice(2).trim());
    } else if (group && line.startsWith("  ") && group.items.length) {
      // A wrapped line of the previous item.
      group.items[group.items.length - 1] += ` ${line.trim()}`;
    }
  }
  return releases;
}

/** "2026-12-04" as "December 4, 2026", in UTC so the day never shifts. */
export function formatDate(iso: string): string {
  return new Date(`${iso}T00:00:00Z`).toLocaleDateString("en-US", {
    year: "numeric",
    month: "long",
    day: "numeric",
    timeZone: "UTC",
  });
}
