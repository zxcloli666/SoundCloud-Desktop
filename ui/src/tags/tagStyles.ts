export const DEFAULT_TAG_COLORS: [string, string] = ['#38bdf8', '#a855f7'];

export const TAG_GRADIENT_PRESETS: Record<string, [string, string]> = {
  aurora: DEFAULT_TAG_COLORS,
  sunset: ['#ff6b4a', '#f59e0b'],
  cyber: ['#06b6d4', '#ec4899'],
  neon: ['#22c55e', '#14b8a6'],
  flame: ['#ef4444', '#f97316'],
  ocean: ['#3b82f6', '#06b6d4'],
  royal: ['#8b5cf6', '#ec4899'],
  void: ['#64748b', '#334155'],
};

export const TAG_GRADIENT_PRESET_IDS = Object.keys(TAG_GRADIENT_PRESETS);

export const TAG_SPECIAL_STYLE_IDS = [
  'xmas26',
  'holo',
  'prism',
  'ember',
  'cyber_glitch',
  'legendary_gold',
  'mythic_void',
] as const;

export type TagSpecialStyleId = (typeof TAG_SPECIAL_STYLE_IDS)[number];

export function resolveTagGradientColors(gradient: string | null | undefined): [string, string] {
  const value = gradient?.trim();
  if (!value) return DEFAULT_TAG_COLORS;
  if (value.startsWith('custom:')) {
    const colors = value.slice('custom:'.length).split(',');
    const [first, second] = colors.map((color) => color.trim());
    if (
      colors.length === 2 &&
      first &&
      second &&
      /^#[0-9a-f]{6}$/i.test(first) &&
      /^#[0-9a-f]{6}$/i.test(second)
    ) {
      return [first, second];
    }
    return DEFAULT_TAG_COLORS;
  }
  return Object.hasOwn(TAG_GRADIENT_PRESETS, value)
    ? (TAG_GRADIENT_PRESETS[value] ?? DEFAULT_TAG_COLORS)
    : DEFAULT_TAG_COLORS;
}

function luminance(hex: string): number {
  const channel = (offset: number) => {
    const value = Number.parseInt(hex.slice(offset, offset + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5);
}

export function tagPalette(gradient: string | null | undefined) {
  const [first, second] = resolveTagGradientColors(gradient);
  const a = luminance(first);
  const b = luminance(second);
  const light = a >= 0.2 && b >= 0.2;
  const adjust = (color: string, level: number) => {
    if (light || level <= 0.18) return color;
    return `color-mix(in srgb-linear, ${color} ${(18 / level).toFixed(2)}%, black)`;
  };
  return {
    '--tag-c1': adjust(first, a),
    '--tag-c2': adjust(second, b),
    '--tag-accent': second,
    color: light ? '#101016' : '#fff',
  };
}
