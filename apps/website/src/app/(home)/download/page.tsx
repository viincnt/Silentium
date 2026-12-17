import { AppleLogoIcon, WindowsLogoIcon } from "@phosphor-icons/react/ssr";
import type { Metadata } from "next";
import { CodeWindow } from "../_components/code-window";
import { Motion } from "../_components/motion";
import { Button, Container, delay, Eyebrow, h1 } from "../_components/ui";
import { buildScript, installCommands, repo } from "../_lib/content";
import { Footer } from "../_sections/footer";
import { Header } from "../_sections/header";

export const metadata: Metadata = {
  title: "Download · Silentium",
  description:
    "Install Silentium with one command on macOS or Windows, download the zip of a release, or build it from source.",
};

const platforms = [
  {
    name: "macOS",
    Icon: AppleLogoIcon,
    needs:
      "macOS 13 or later, Apple silicon. An Intel build is published but untested.",
    window: "zsh — macOS",
    install: installCommands.macos,
    uninstall: installCommands.macosUninstall,
    notes: [
      "Installs Silentium.app into /Applications (or ~/Applications).",
      "The app is not notarized yet: if macOS asks, right-click it and choose Open.",
    ],
  },
  {
    name: "Windows",
    Icon: WindowsLogoIcon,
    needs:
      "64-bit Windows 10 or later. Published, but not yet run by a person.",
    window: "PowerShell — Windows",
    install: installCommands.windows,
    uninstall: installCommands.windowsUninstall,
    notes: [
      "Installs silentium.exe for your user and adds a Start menu shortcut. No administrator rights.",
      "SmartScreen may warn the first time: the app is not signed yet.",
    ],
  },
];

export default function DownloadPage() {
  return (
    <div className="landing flex-1">
      <Motion />
      <Header />
      <main>
        <Container className="pt-20 pb-28">
          <Eyebrow>Download</Eyebrow>
          <h1 className={h1}>Get Silentium</h1>
          <p className="mt-5 max-w-[640px] text-lg leading-8 text-mute">
            Paste one line in a terminal. It downloads the latest release,
            checks it against the SHA-256 the release publishes, and installs
            it. Nothing is installed if the check fails.
          </p>

          <div className="mt-14 grid gap-10 lg:grid-cols-2">
            {platforms.map((p, i) => (
              <section key={p.name} data-reveal style={delay(2 + i)}>
                <h2 className="flex items-center gap-2.5 text-xl font-semibold">
                  <p.Icon size={22} weight="fill" aria-hidden />
                  {p.name}
                </h2>
                <p className="mt-2 text-sm leading-6 text-mute">{p.needs}</p>
                <div className="mt-5">
                  <CodeWindow code={p.install} title={p.window} step={0} />
                </div>
                <ul className="mt-5 space-y-2 text-sm leading-6 text-mute">
                  {p.notes.map((n) => (
                    <li key={n}>{n}</li>
                  ))}
                </ul>
                <p className="mt-4 text-sm text-mute">
                  To remove it:{" "}
                  <code className="break-all font-mono text-xs">
                    {p.uninstall}
                  </code>
                </p>
              </section>
            ))}
          </div>

          <div className="mt-20 grid gap-10 border-t border-line pt-12 lg:grid-cols-2">
            <section>
              <h2 className="text-xl font-semibold">Or download the zip</h2>
              <p className="mt-3 max-w-[480px] text-sm leading-7 text-mute">
                Every release lists a zip for each system and a{" "}
                <code className="font-mono">SHA256SUMS.txt</code> to check it
                against. Once installed, the app updates itself from Settings →
                About.
              </p>
              <div className="mt-5">
                <Button href={`${repo}/releases/latest`}>Latest release</Button>
              </div>
            </section>
            <section>
              <h2 className="text-xl font-semibold">Or build it</h2>
              <p className="mt-3 max-w-[480px] text-sm leading-7 text-mute">
                You need Rust (stable), Node.js with pnpm, and on macOS, Xcode
                with the Metal toolchain.
              </p>
              <div className="mt-5">
                <CodeWindow
                  code={buildScript}
                  title="zsh — ~/Developer"
                  step={0}
                />
              </div>
            </section>
          </div>
        </Container>
      </main>
      <Footer />
    </div>
  );
}
