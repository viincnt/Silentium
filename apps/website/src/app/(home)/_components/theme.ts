// Mirrors apps/desktop/src/theme.rs so the page shows the app's real colours.

export const APP = {
  bg: "#1e2024",
  card: "#2b2e33",
  border: "#33363c",
  hover: "#383b41",
  text: "#d8dadf",
  muted: "#8b8f98",
  green: "#8fb573",
  selection: "#3d4450",
};

export const ANSI = [
  0x000000, 0xe0575b, 0x8fb573, 0xe5c07b, 0x61afef, 0xc678dd, 0x56b6c2,
  0xd8dadf, 0x5c6370, 0xf06e72, 0xa5cc89, 0xf0d28f, 0x7ec0f5, 0xd78ae8,
  0x6fcbd6, 0xffffff,
];

export function indexed(i: number): number {
  if (i < 16) return ANSI[i];
  if (i < 232) {
    const n = i - 16;
    const level = (v: number) => (v === 0 ? 0 : 55 + 40 * v);
    return (
      (level(Math.floor(n / 36)) << 16) |
      (level(Math.floor(n / 6) % 6) << 8) |
      level(n % 6)
    );
  }
  const v = 8 + 10 * (i - 232);
  return (v << 16) | (v << 8) | v;
}

export const ansiHex = (i: number) =>
  `#${ANSI[i].toString(16).padStart(6, "0")}`;
