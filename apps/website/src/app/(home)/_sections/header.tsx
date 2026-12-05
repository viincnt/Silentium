import { GithubLogoIcon } from "@phosphor-icons/react/ssr";
import Link from "next/link";
import { Button, Container, Logo, SmartLink } from "../_components/ui";
import { navLinks, repo } from "../_lib/content";

export function Header() {
  return (
    // .site-header: the hairline fades in on scroll (landing.css).
    <header className="site-header sticky top-0 z-30 border-b border-line bg-paper/80 backdrop-blur-lg backdrop-saturate-[1.8]">
      <Container className="flex h-16 items-center justify-between">
        <div className="flex items-center gap-10">
          <Link
            href="/"
            className="flex items-center gap-2.5 text-[15px] font-semibold tracking-[-0.01em]"
          >
            <Logo />
            Silentium
          </Link>
          <nav className="hidden items-center gap-7 text-sm text-mute md:flex">
            {navLinks.map((l) => (
              <SmartLink
                key={l.href}
                href={l.href}
                className="transition-colors hover:text-ink"
              >
                {l.label}
              </SmartLink>
            ))}
          </nav>
        </div>
        <div className="flex items-center gap-2">
          <SmartLink
            href={repo}
            className="hidden items-center gap-2 px-3 text-sm text-mute transition-colors hover:text-ink sm:inline-flex"
          >
            <GithubLogoIcon size={16} aria-hidden />
            GitHub
          </SmartLink>
          <Button href="/#install" primary small>
            Build it
          </Button>
        </div>
      </Container>
    </header>
  );
}
