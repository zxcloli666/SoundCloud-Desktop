import type { RecapActKind } from '../core/gen/rpc';
import type { Rgb, SceneColors } from '../home/scene/ambientMatter';

export type RecapPalette = {
  accent: string;
  secondary: string;
  scene: SceneColors;
};

function hslToRgb(h: number, s: number, l: number): Rgb {
  const hue = ((h % 360) + 360) % 360;
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const x = c * (1 - Math.abs(((hue / 60) % 2) - 1));
  const m = l - c / 2;
  let r = 0;
  let g = 0;
  let b = 0;
  if (hue < 60) [r, g, b] = [c, x, 0];
  else if (hue < 120) [r, g, b] = [x, c, 0];
  else if (hue < 180) [r, g, b] = [0, c, x];
  else if (hue < 240) [r, g, b] = [0, x, c];
  else if (hue < 300) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  return [r + m, g + m, b + m];
}

function makePalette(hue: number, secondaryHue: number): RecapPalette {
  return {
    accent: `hsl(${hue} 92% 58%)`,
    secondary: `hsl(${secondaryHue} 82% 56%)`,
    scene: [
      [0.04, 0.04, 0.06],
      hslToRgb(hue, 0.88, 0.52),
      hslToRgb(secondaryHue, 0.78, 0.44),
      hslToRgb((hue + 24) % 360, 0.95, 0.66),
    ],
  };
}

export const ACT_PALETTES: Record<RecapActKind, RecapPalette> = {
  opening: makePalette(20, 345),
  timeAndScale: makePalette(26, 200),
  dropTrap: makePalette(12, 348),
  quizArtist: makePalette(272, 20),
  topArtist: makePalette(340, 22),
  quizTrack: makePalette(258, 36),
  topTracks: makePalette(18, 36),
  crownAndSecrets: makePalette(42, 22),
  nightVsDay: makePalette(242, 20),
  obsessions: makePalette(312, 252),
  erasAndPivot: makePalette(162, 28),
  sonicGalaxy: makePalette(224, 286),
  undergroundAndTime: makePalette(148, 212),
  soundTwin: makePalette(292, 198),
  archetypeFinale: makePalette(20, 268),
};

export function paletteForAct(act: RecapActKind | undefined, archetypeHue?: number): RecapPalette {
  if (act === 'archetypeFinale' && typeof archetypeHue === 'number') {
    return makePalette(archetypeHue, (archetypeHue + 52) % 360);
  }
  if (act && act in ACT_PALETTES) {
    return ACT_PALETTES[act];
  }
  return ACT_PALETTES.opening;
}

export function paletteForMode(
  mode: string,
  act: RecapActKind | undefined,
  archetypeHue?: number,
): RecapPalette {
  if (mode === 'explorer') {
    return makePalette(214, 18);
  }
  if (mode === 'studio') {
    return makePalette(typeof archetypeHue === 'number' ? archetypeHue : 20, 232);
  }
  return paletteForAct(act, archetypeHue);
}

export const CLUSTER_HEX = ['#ff5500', '#38bdf8', '#a855f7', '#22c55e'];
