import type { Metadata } from "next";
import { Motion } from "./_components/motion";
import { Faq } from "./_sections/faq";
import { Features } from "./_sections/features";
import { Footer } from "./_sections/footer";
import { Header } from "./_sections/header";
import { Hero } from "./_sections/hero";
import { Status } from "./_sections/status";

export const metadata: Metadata = {
  title: "Silentium: a terminal emulator in Rust",
  description:
    "Silentium runs your own $SHELL and draws it on the GPU with GPUI. Written in Rust. Open source, MIT or Apache-2.0.",
};

export default function HomePage() {
  return (
    <div className="landing flex-1">
      <Motion />
      <Header />
      <main>
        <Hero />
        <Features />
        <Status />
        <Faq />
      </main>
      <Footer />
    </div>
  );
}
