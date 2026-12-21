import type { AmbientSceneView, GlowSceneView } from '../core/gen/rpc';

export type WallView = {
  url: string | null;
  opacity: number;
  dim: number;
  blur: number;
};

export type GlowLevel = 'calm' | 'page' | 'star';

export type CoverTintView = {
  enabled: boolean;
  animate: boolean;
  a: string | null;
  b: string | null;
};

export type StarPerf = {
  light: boolean;
  ratio: number;
};

export type PageGlowData = {
  level: GlowLevel;
  colors: readonly string[] | null;
  stars: readonly string[] | null;
  noMotion?: boolean;
};

export function sameWall(a: WallView, b: WallView): boolean {
  return a.url === b.url && a.opacity === b.opacity && a.dim === b.dim && a.blur === b.blur;
}

export function sameGlow(a: GlowSceneView | undefined, b: GlowSceneView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.live === b.live &&
    a.animate === b.animate &&
    a.drift === b.drift &&
    a.a === b.a &&
    a.b === b.b &&
    a.c === b.c
  );
}

export function sameCoverTint(a: CoverTintView, b: CoverTintView): boolean {
  return a.enabled === b.enabled && a.animate === b.animate && a.a === b.a && a.b === b.b;
}

export function sameAmbient(
  a: AmbientSceneView | undefined,
  b: AmbientSceneView | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.live === b.live && a.animate === b.animate && a.cover_raw === b.cover_raw;
}

export function sameStarPerf(a: StarPerf, b: StarPerf): boolean {
  return a.light === b.light && a.ratio === b.ratio;
}

export function packList(items: readonly string[]): string {
  return items.join('|');
}

export function unpackList(raw: string | null): readonly string[] | null {
  if (!raw) return null;
  const parts = raw.split('|').filter(Boolean);
  return parts.length > 0 ? parts : null;
}
