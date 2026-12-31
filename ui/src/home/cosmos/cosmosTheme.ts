export type Rgb = [number, number, number];

export type CosmosPalette = {
  light: boolean;
  accent: Rgb;
  bgInner: string;
  bgMid: string;
  bgOuter: string;
  ring: string;
  axis: string;
  edge: string;
  familiarCore: string;
  familiarGlow: Rgb;
  discoverCore: string;
  discoverGlow: Rgb;
  discoverViolet: Rgb;
  moodCool: Rgb;
  moodWarm: Rgb;
  avoidCore: string;
  avoidGlow: Rgb;
  clusterColors: readonly [Rgb, Rgb, Rgb, Rgb];
  clusterLabel: string;
  clusterLabelActive: string;
  clusterPillBg: string;
  coreRing: string;
};

export function rgba(rgb: Rgb, a: number): string {
  return `rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, ${a.toFixed(3)})`;
}

export function mixRgb(a: Rgb, b: Rgb, t: number): Rgb {
  const k = Math.max(0, Math.min(1, t));
  return [
    Math.round(a[0] + (b[0] - a[0]) * k),
    Math.round(a[1] + (b[1] - a[1]) * k),
    Math.round(a[2] + (b[2] - a[2]) * k),
  ];
}

function readAccentRgb(): Rgb {
  if (typeof getComputedStyle !== 'function' || typeof document === 'undefined') {
    return [255, 85, 0];
  }
  const raw = getComputedStyle(document.documentElement).getPropertyValue('--accent-rgb').trim();
  const parts = raw.split(/\s+/).map(Number);
  if (parts.length >= 3 && parts.every((n) => Number.isFinite(n))) {
    return [parts[0]!, parts[1]!, parts[2]!];
  }
  return [255, 85, 0];
}

export function readCosmosPalette(): CosmosPalette {
  const light =
    typeof document !== 'undefined' && document.documentElement?.dataset?.scheme === 'white';
  const accent = readAccentRgb();
  if (light) {
    return {
      light: true,
      accent,
      bgInner: '#ffffff',
      bgMid: '#f4f2fa',
      bgOuter: '#e9e7f4',
      ring: 'rgba(28, 25, 42, 0.11)',
      axis: 'rgba(28, 25, 42, 0.08)',
      edge: 'rgba(54, 48, 86, 0.14)',
      familiarCore: `rgb(${accent[0]}, ${accent[1]}, ${accent[2]})`,
      familiarGlow: accent,
      discoverCore: '#0284c7',
      discoverGlow: [14, 165, 233],
      discoverViolet: [109, 40, 217],
      moodCool: [79, 70, 229],
      moodWarm: [217, 119, 6],
      avoidCore: '#e11d48',
      avoidGlow: [225, 29, 72],
      clusterColors: [
        [234, 88, 12],
        [2, 132, 199],
        [124, 58, 237],
        [5, 150, 105],
      ],
      clusterLabel: 'rgba(28, 25, 42, 0.78)',
      clusterLabelActive: '#14111f',
      clusterPillBg: 'rgba(255, 255, 255, 0.78)',
      coreRing: 'rgba(28, 25, 42, 0.16)',
    };
  }
  return {
    light: false,
    accent,
    bgInner: '#13111c',
    bgMid: '#0b0c14',
    bgOuter: '#06070c',
    ring: 'rgba(255, 255, 255, 0.09)',
    axis: 'rgba(255, 255, 255, 0.055)',
    edge: 'rgba(186, 210, 255, 0.14)',
    familiarCore: '#ffb076',
    familiarGlow: accent,
    discoverCore: '#7dd3fc',
    discoverGlow: [56, 189, 248],
    discoverViolet: [167, 139, 250],
    moodCool: [99, 102, 241],
    moodWarm: [251, 191, 36],
    avoidCore: '#fb7185',
    avoidGlow: [244, 63, 94],
    clusterColors: [
      [251, 146, 60],
      [56, 189, 248],
      [167, 139, 250],
      [52, 211, 153],
    ],
    clusterLabel: 'rgba(255, 255, 255, 0.74)',
    clusterLabelActive: '#ffffff',
    clusterPillBg: 'rgba(12, 13, 22, 0.68)',
    coreRing: 'rgba(255, 255, 255, 0.18)',
  };
}
