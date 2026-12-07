export const COVER_ACCENTS = [
  '#ff6a3d',
  '#f2a516',
  '#5fbf3a',
  '#14b8a6',
  '#3b95f5',
  '#6d68f2',
  '#a855f7',
  '#ec4f9c',
] as const;

const DARK_INK = '#17141d';
const LIGHT_INK = '#ffffff';

export function accentColor(accent: number | null | undefined): string {
  const index = accent ?? 0;
  return COVER_ACCENTS[index >= 0 && index < COVER_ACCENTS.length ? index : 0] ?? COVER_ACCENTS[0];
}

function channel(value: number): number {
  const c = value / 255;
  return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
}

function hexLuminance(hex: string): number {
  const value = Number.parseInt(hex.slice(1), 16);
  const r = (value >> 16) & 255;
  const g = (value >> 8) & 255;
  const b = value & 255;
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

export function accentInk(accent: number | null | undefined): string {
  const light = hexLuminance(accentColor(accent));
  const onWhite = 1.05 / (light + 0.05);
  const onDark = (light + 0.05) / (hexLuminance(DARK_INK) + 0.05);
  return onWhite >= onDark ? LIGHT_INK : DARK_INK;
}
