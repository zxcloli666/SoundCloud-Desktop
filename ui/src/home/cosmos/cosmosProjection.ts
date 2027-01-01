import type { ProjectedAvoid, ProjectedCluster } from './cosmosOverlays';
import type { CosmosAnchor, CosmosCluster, CosmosStar } from './types';

export type CosmosMetrics = {
  cx: number;
  cy: number;
  maxR: number;
};

export function cosmosMetrics(width: number, height: number): CosmosMetrics {
  return {
    cx: width * 0.5,
    cy: height * 0.5,
    maxR: Math.max(48, Math.min(width, height) * 0.43),
  };
}

export function hashPhase(key: string): number {
  let h = 0;
  for (let i = 0; i < key.length; i += 1) {
    h = (h * 31 + key.charCodeAt(i)) | 0;
  }
  return ((h >>> 0) % 628) / 100;
}

export function approach(
  current: number,
  target: number,
  k: number,
  eps: number,
): [number, boolean] {
  const diff = target - current;
  if (Math.abs(diff) > eps) return [current + diff * k, true];
  return [target, false];
}

export function starRadius(star: CosmosStar, popShift: number): number {
  const plays = star.play_count ?? 0;
  const logPop = plays > 0 ? Math.min(1, Math.log10(plays + 10) / 7) : 0.35;
  const popGain = popShift * (logPop - 0.5) * 1.4;
  const base = star.picked ? 5.2 : 2.55;
  return Math.max(1.8, base + logPop * (star.picked ? 1.8 : 1.0) + popGain);
}

export function projectStarCoords(
  x: number,
  y: number,
  familiar: boolean,
  orbitScale: number,
  m: CosmosMetrics,
): [number, number] {
  const radial = Math.hypot(x, y);
  const orbitBoost = familiar ? 0.84 + orbitScale * 0.14 : orbitScale;
  const clamped = radial > 0.0001 ? Math.min(0.96, radial * orbitBoost) / radial : 1;
  return [m.cx + x * clamped * m.maxR, m.cy + y * clamped * m.maxR];
}

export function projectClusters(
  clusters: ReadonlyArray<CosmosCluster>,
  selectedId: number | null,
  hoverId: number | null,
  m: CosmosMetrics,
): ProjectedCluster[] {
  return clusters.map((cluster) => {
    const r = Math.max(22, Math.min(44, m.maxR * (0.22 + Math.min(0.45, cluster.share) * 0.35)));
    return {
      cluster,
      sx: m.cx + cluster.x * m.maxR * 0.82,
      sy: m.cy + cluster.y * m.maxR * 0.82,
      r,
      selected: selectedId === cluster.id || (selectedId === null && cluster.active),
      hovered: hoverId === cluster.id,
    };
  });
}

export function projectAvoids(
  anchors: ReadonlyArray<CosmosAnchor>,
  m: CosmosMetrics,
): ProjectedAvoid[] {
  const total = anchors.length;
  return anchors.map((anchor, idx) => {
    const hasCoords =
      typeof anchor.x === 'number' &&
      Number.isFinite(anchor.x) &&
      typeof anchor.y === 'number' &&
      Number.isFinite(anchor.y);
    if (hasCoords) {
      return {
        anchor,
        sx: m.cx + Math.max(-1, Math.min(1, anchor.x!)) * m.maxR * 0.9,
        sy: m.cy + Math.max(-1, Math.min(1, anchor.y!)) * m.maxR * 0.9,
      };
    }
    const angle = Math.PI * 0.75 + (idx * Math.PI * 2) / Math.max(1, total);
    return {
      anchor,
      sx: m.cx + Math.cos(angle) * m.maxR * 0.86,
      sy: m.cy + Math.sin(angle) * m.maxR * 0.86,
    };
  });
}
