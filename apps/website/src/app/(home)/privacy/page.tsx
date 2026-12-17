import type { Metadata } from "next";
import { LegalPage, List, Section } from "../_components/legal";
import { repo } from "../_lib/content";

export const metadata: Metadata = {
  title: "Privacy Policy · Silentium",
  description:
    "Silentium collects nothing. No data, no telemetry, no tracking. One optional update check.",
};

export default function PrivacyPage() {
  return (
    <LegalPage
      eyebrow="Legal"
      title="Privacy Policy"
      lead="Silentium collects no data about you. None."
      updated="December 17, 2026"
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
          <li>No phoning home: the only request is the update check below.</li>
        </List>
      </Section>
      <Section title="The update check">
        <p>
          When it starts, Silentium asks GitHub for the latest release of its
          repository (one request to <code>api.github.com</code>). The only
          thing it sends is its version, in the user agent, and what GitHub sees
          of any request, such as your IP address. Nothing about you or your
          machine is added. You can turn this off in Settings → About; the check
          you start yourself with the button still works.
        </p>
        <p>
          Installing an update downloads a file from the same release on GitHub
          and checks it against the checksums published with it. This only
          happens when you press the button.
        </p>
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
