export type CosmosPalette = {
  light: boolean;
  accent: [number, number, number];
  bgInner: string;
  bgMid: string;
  bgOuter: string;
  ring: string;
  axis: string;
  edge: string;
  familiarCore: string;
  familiarGlow: [number, number, number];
  discoverCore: string;
  discoverGlow: [number, number, number];
  discoverViolet: [number, number, number];
  coreRing: string;
};

export function rgba(rgb: [number, number, number], a: number): string {
  return `rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, ${a.toFixed(3)})`;
}

function readAccentRgb(): [number, number, number] {
  if (typeof window === 'undefined') return [255, 85, 0];
  const raw = getComputedStyle(document.documentElement).getPropertyValue('--accent-rgb').trim();
  const parts = raw.split(/\s+/).map(Number);
  if (parts.length >= 3 && parts.every((n) => Number.isFinite(n))) {
    return [parts[0]!, parts[1]!, parts[2]!];
  }
  return [255, 85, 0];
}

export function readCosmosPalette(): CosmosPalette {
  const light =
    typeof document !== 'undefined' && document.documentElement.dataset.scheme === 'white';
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
    coreRing: 'rgba(255, 255, 255, 0.18)',
  };
}
