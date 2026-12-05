import type { Metadata } from "next";
import { LegalPage, List, Section } from "../_components/legal";
import { repo } from "../_lib/content";

export const metadata: Metadata = {
  title: "Terms of Use · Silentium",
  description:
    "Silentium is open source, dual licensed under MIT or Apache-2.0.",
};

export default function TermsPage() {
  return (
    <LegalPage
      eyebrow="Legal"
      title="Terms of Use"
      lead="Silentium is free, open source software. These terms are, practically, its license."
      updated="December 4, 2026"
    >
      <Section title="License">
        <p>Silentium is dual licensed under your choice of:</p>
        <List>
          <li>
            the{" "}
            <a
              href={`${repo}/blob/main/LICENSE-MIT`}
              target="_blank"
              rel="noopener noreferrer"
            >
              MIT License
            </a>
            , or
          </li>
          <li>
            the{" "}
            <a
              href={`${repo}/blob/main/LICENSE-APACHE`}
              target="_blank"
              rel="noopener noreferrer"
            >
              Apache License, Version 2.0
            </a>
            .
          </li>
        </List>
        <p>
          You may use, copy, modify, merge, publish, distribute and sublicense
          the software, including for commercial purposes, under the terms of
          either license. If those terms conflict with this page, the license
          text wins.
        </p>
        <p>Copyright (c) 2026 Vincent Matthew.</p>
      </Section>
      <Section title="No warranty">
        <p>
          Silentium is provided <strong>&quot;as is&quot;</strong>, without
          warranty of any kind, express or implied, including but not limited to
          merchantability, fitness for a particular purpose and
          non-infringement. It is early software and may have bugs.
        </p>
      </Section>
      <Section title="Limitation of liability">
        <p>
          To the maximum extent permitted by law, the authors and contributors
          are not liable for any claim, damages or other liability arising from
          the use of, or inability to use, the software. A terminal runs
          whatever commands you give it, so you are responsible for what you
          run.
        </p>
      </Section>
      <Section title="Third-party components">
        <p>
          Silentium includes or depends on third-party open source software,
          such as GPUI, <code>alacritty_terminal</code> and the OpenMono font
          (SIL Open Font License). Each is covered by its own license.
        </p>
      </Section>
      <Section title="Contributions">
        <p>
          Unless you state otherwise, any contribution you intentionally submit
          to the project is licensed under the same MIT OR Apache-2.0 terms,
          with no additional conditions.
        </p>
      </Section>
      <Section title="Trademarks">
        <p>
          The name &quot;Silentium&quot; and its logo are not licensed for use
          in a way that suggests endorsement of a modified version.
        </p>
      </Section>
      <Section title="Privacy">
        <p>
          See the <a href="/privacy">Privacy Policy</a>. In short: nothing is
          collected.
        </p>
      </Section>
    </LegalPage>
  );
}
