import type { RecapData, RecapGalaxyPoint } from '../../core/gen/rpc';
import { CLUSTER_HEX } from '../palettes';
import type { PreviewTarget } from '../useRecapAudio';

export type ViewTransform = { scale: number; ox: number; oy: number };
export type CanvasSize = { w: number; h: number };
export type DragState = {
  active: boolean;
  sx: number;
  sy: number;
  ox: number;
  oy: number;
  moved: boolean;
};

export type ProjectedPoint = {
  pt: RecapGalaxyPoint;
  sx: number;
  sy: number;
  weight: number;
  baseR: number;
  isHover: boolean;
  isPlay: boolean;
  color: string;
};

export const DEFAULT_TRANSFORM: ViewTransform = { scale: 1, ox: 0, oy: 0 };

export function worldToScreen(
  x: number,
  y: number,
  size: CanvasSize,
  transform: ViewTransform,
): { sx: number; sy: number } {
  const pad = Math.min(size.w, size.h) * 0.41;
  return {
    sx: size.w * 0.5 + transform.ox + x * pad * transform.scale,
    sy: size.h * 0.5 + transform.oy - y * pad * transform.scale,
  };
}

export function buildClusterColorLookup(
  clusters: RecapData['sonic']['clusters'],
): (id: number) => string {
  const map = new Map<number, string>();
  for (const c of clusters) {
    map.set(c.id, c.color_hex || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500');
  }
  return (id: number): string => map.get(id) ?? CLUSTER_HEX[id % CLUSTER_HEX.length] ?? '#ff5500';
}

export function hitTestPoint(
  points: RecapGalaxyPoint[],
  mx: number,
  my: number,
  size: CanvasSize,
  transform: ViewTransform,
): RecapGalaxyPoint | null {
  let best: { pt: RecapGalaxyPoint; dist: number } | null = null;
  for (const pt of points) {
    const p = worldToScreen(pt.x, pt.y, size, transform);
    const dist = Math.hypot(p.sx - mx, p.sy - my);
    if (dist <= 18 && (!best || dist < best.dist)) {
      best = { pt, dist };
    }
  }
  return best?.pt ?? null;
}

export function projectGalaxyPoints(
  points: RecapGalaxyPoint[],
  size: CanvasSize,
  transform: ViewTransform,
  hoveredUrn: string | null,
  playingUrn: string | null,
  clusterColor: (id: number) => string,
): ProjectedPoint[] {
  const maxPlays = Math.max(1, ...points.map((p) => p.plays));
  const ordered = [...points].sort((a, b) => {
    const aPri = hoveredUrn === a.urn || playingUrn === a.urn ? 1 : 0;
    const bPri = hoveredUrn === b.urn || playingUrn === b.urn ? 1 : 0;
    if (aPri !== bPri) return bPri - aPri;
    return b.plays - a.plays;
  });

  return ordered.map((pt) => {
    const { sx, sy } = worldToScreen(pt.x, pt.y, size, transform);
    const weight = Math.sqrt(pt.plays / maxPlays);
    return {
      pt,
      sx,
      sy,
      weight,
      baseR: 4.2 + weight * 8.5,
      isHover: hoveredUrn === pt.urn,
      isPlay: playingUrn === pt.urn,
      color: clusterColor(pt.cluster_id),
    };
  });
}

export function clampZoomScale(scale: number, deltaY: number): number {
  const factor = deltaY < 0 ? 1.14 : 0.88;
  return Math.max(0.65, Math.min(3.4, scale * factor));
}

export function clampTooltipPos(
  tipPos: { x: number; y: number },
  size: CanvasSize,
): { left: number; top: number } {
  return {
    left: Math.min(size.w - 230, Math.max(12, tipPos.x + 16)),
    top: Math.min(size.h - 86, Math.max(54, tipPos.y - 20)),
  };
}

export function toPreviewTarget(pt: RecapGalaxyPoint): PreviewTarget {
  return {
    urn: pt.urn,
    title: pt.title,
    artistName: pt.artist_name,
    artworkUrl: pt.artwork_url ?? null,
    startMs: pt.highlight?.start_ms ?? 0,
    lengthMs: pt.highlight?.length_ms ?? 20_000,
  };
}
