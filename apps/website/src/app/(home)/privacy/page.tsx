import type { Metadata } from "next";
import { LegalPage, List, Section } from "../_components/legal";
import { repo } from "../_lib/content";

export const metadata: Metadata = {
  title: "Privacy Policy · Silentium",
  description:
    "Silentium collects nothing. No data, no telemetry, no tracking.",
};

export default function PrivacyPage() {
  return (
    <LegalPage
      eyebrow="Legal"
      title="Privacy Policy"
      lead="Silentium collects no data about you. None."
      updated="December 4, 2026"
    >
      <Section title="What Silentium does not do">
        <List>
          <li>No telemetry, analytics or usage statistics.</li>
          <li>No crash reports sent anywhere.</li>
          <li>No accounts, sign-ins or identifiers.</li>
          <li>No cookies, fingerprinting or tracking of any kind.</li>
          <li>
            No advertising, and no sharing or selling of data, because there is
            no data.
          </li>
          <li>
            No network connections of its own. The app does not phone home and
            does not check for updates by itself.
          </li>
        </List>
      </Section>
      <Section title="What it does on your machine">
        <p>
          Silentium runs your own <code>$SHELL</code> inside a pseudo-terminal
          and draws the output. Everything you type and everything your programs
          print stays on your computer. Silentium does not store, log or
          transmit it.
        </p>
        <p>
          Anything you run inside the terminal (for example <code>ssh</code>,{" "}
          <code>curl</code> or <code>git</code>) is a separate program with its
          own behavior. Whatever network traffic those programs create is
          theirs, not Silentium&apos;s.
        </p>
      </Section>
      <Section title="This website">
        <p>
          The website does not use cookies, analytics or third-party trackers.
          Like any web host, the hosting provider may keep standard server logs
          (such as IP address and requested URL) for operational and security
          reasons. Silentium does not have access to or use those logs for
          tracking.
        </p>
        <p>
          Links to external sites, such as GitHub, are governed by those
          sites&apos; own policies.
        </p>
      </Section>
      <Section title="Changes">
        <p>
          If this policy changes, the new version will be published here with an
          updated date. Since the software collects nothing, we do not expect
          that to happen in a way that matters.
        </p>
      </Section>
      <Section title="Contact">
        <p>
          Questions? Open an issue on the{" "}
          <a href={`${repo}/issues`} target="_blank" rel="noopener noreferrer">
            GitHub repository
          </a>
          .
        </p>
      </Section>
    </LegalPage>
  );
}
