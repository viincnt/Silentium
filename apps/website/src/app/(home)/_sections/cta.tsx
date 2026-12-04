import { Button, Container, delay, h1 } from "../_components/ui";
import { changelog, repo } from "../_lib/content";

export function Cta() {
  return (
    <section className="py-32 text-center">
      <Container>
        <h2 className={`${h1} mx-auto max-w-[680px] text-balance`} data-reveal>
          Follow along while it grows up.
        </h2>
        <p
          className="mx-auto mt-5 max-w-md leading-7 text-mute"
          data-reveal
          style={delay(1)}
        >
          Star the repo, read the code or open an issue.
        </p>
        <div
          className="mt-9 flex flex-wrap justify-center gap-2.5"
          data-reveal
          style={delay(2)}
        >
          <Button href={repo} primary>
            Star on GitHub
          </Button>
          <Button href={changelog}>Changelog</Button>
        </div>
      </Container>
    </section>
  );
}
