import { RootProvider } from "fumadocs-ui/provider/next";
import "./global.css";
import { Mona_Sans } from "next/font/google";
import localFont from "next/font/local";
import { motionBootstrap } from "./(home)/_components/motion-bootstrap";

// Interface and display: Mona Sans, a grotesk drawn for developer products.
const sans = Mona_Sans({
  subsets: ["latin"],
  variable: "--font-mona",
  display: "swap",
});

// The font Silentium itself ships (OpenMono Nerd, SIL OFL 1.1), subset to Latin.
const mono = localFont({
  src: [
    { path: "../fonts/OpenMono-Regular.woff2", weight: "400", style: "normal" },
    { path: "../fonts/OpenMono-Bold.woff2", weight: "700", style: "normal" },
  ],
  variable: "--font-openmono",
  display: "swap",
});

export default function Layout({ children }: LayoutProps<"/">) {
  return (
    <html
      lang="en"
      className={`${sans.variable} ${mono.variable}`}
      suppressHydrationWarning
    >
      <head>
        {/* biome-ignore lint/security/noDangerouslySetInnerHtml: static bootstrap, no input */}
        <script dangerouslySetInnerHTML={{ __html: motionBootstrap }} />
      </head>
      <body className="flex min-h-screen flex-col">
        <RootProvider>{children}</RootProvider>
      </body>
    </html>
  );
}
