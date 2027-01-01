import {
  approach,
  cosmosMetrics,
  hashPhase,
  projectAvoids,
  projectClusters,
  projectStarCoords,
  starRadius,
} from './cosmosProjection';
import { type ProjectedStar, renderCosmos } from './cosmosRender';
import { type CosmosPalette, readCosmosPalette } from './cosmosTheme';
import type { CosmosAnchor, CosmosCluster, CosmosStar } from './types';

export type CosmosTuning = {
  discovery: number;
  popularity: number;
  energy: number;
  mood: number;
  focus: number;
  seedCount: number;
  loading: boolean;
};

export type CosmosHover = {
  star: CosmosStar;
  x: number;
  y: number;
};

type StarNode = {
  star: CosmosStar;
  x: number;
  y: number;
  tx: number;
  ty: number;
  radius: number;
  targetRadius: number;
  alpha: number;
  targetAlpha: number;
  twinklePhase: number;
  removing: boolean;
};

export class CosmosSimulation {
  private nodes = new Map<string, StarNode>();
  private clusters: ReadonlyArray<CosmosCluster> = [];
  private selectedClusterId: number | null = null;
  private avoidAnchors: ReadonlyArray<CosmosAnchor> = [];
  private tuning: CosmosTuning = {
    discovery: 0.5,
    popularity: 0.5,
    energy: 0.5,
    mood: 0.5,
    focus: 0.5,
    seedCount: 0,
    loading: false,
  };
  private orbitScale = 1;
  private targetOrbitScale = 1;
  private popShift = 0;
  private targetPopShift = 0;
  private energy = 0.5;
  private mood = 0.5;
  private focus = 0.5;
  private hoverId: string | null = null;
  private hoverClusterId: number | null = null;
  private palette: CosmosPalette = readCosmosPalette();
  private width = 1;
  private height = 1;

  refreshPalette() {
    this.palette = readCosmosPalette();
  }

  setSize(width: number, height: number) {
    this.width = Math.max(1, width);
    this.height = Math.max(1, height);
  }

  setTuning(next: CosmosTuning) {
    this.tuning = next;
    this.targetOrbitScale = 0.74 + next.discovery * 0.44;
    this.targetPopShift = (next.popularity - 0.5) * 2;
    for (const node of this.nodes.values()) {
      if (!node.removing) node.targetRadius = starRadius(node.star, this.targetPopShift);
    }
  }

  setClusters(clusters: ReadonlyArray<CosmosCluster>, selectedId: number | null) {
    this.clusters = clusters;
    this.selectedClusterId = selectedId;
  }

  setAvoidAnchors(anchors: ReadonlyArray<CosmosAnchor>) {
    this.avoidAnchors = anchors;
  }

  setStars(stars: ReadonlyArray<CosmosStar>) {
    const incoming = new Set<string>();
    for (const star of stars) {
      incoming.add(star.id);
      const existing = this.nodes.get(star.id);
      const targetRadius = starRadius(star, this.targetPopShift);
      if (existing) {
        existing.star = star;
        existing.tx = star.x;
        existing.ty = star.y;
        existing.targetRadius = targetRadius;
        existing.targetAlpha = star.picked ? 1 : 0.76;
        existing.removing = false;
      } else {
        this.nodes.set(star.id, {
          star,
          x: star.x * 0.55,
          y: star.y * 0.55,
          tx: star.x,
          ty: star.y,
          radius: 0.5,
          targetRadius,
          alpha: 0,
          targetAlpha: star.picked ? 1 : 0.76,
          twinklePhase: hashPhase(star.id),
          removing: false,
        });
      }
    }
    for (const [id, node] of this.nodes) {
      if (!incoming.has(id)) {
        node.removing = true;
        node.targetAlpha = 0;
        node.targetRadius = 0.4;
      }
    }
  }

  snapToTargets() {
    this.orbitScale = this.targetOrbitScale;
    this.popShift = this.targetPopShift;
    this.energy = this.tuning.energy;
    this.mood = this.tuning.mood;
    this.focus = this.tuning.focus;
    for (const [id, node] of this.nodes) {
      if (node.removing) {
        this.nodes.delete(id);
        continue;
      }
      node.x = node.tx;
      node.y = node.ty;
      node.radius = node.targetRadius;
      node.alpha = node.targetAlpha;
    }
  }

  step(dtMs: number): boolean {
    const dt = Math.min(Math.max(dtMs, 1), 64) / 1000;
    const k = 1 - Math.exp(-dt * 9.5);
    let moving = false;

    const sOrbit = approach(this.orbitScale, this.targetOrbitScale, k, 0.0015);
    this.orbitScale = sOrbit[0];
    moving ||= sOrbit[1];

    const sPop = approach(this.popShift, this.targetPopShift, k, 0.002);
    this.popShift = sPop[0];
    moving ||= sPop[1];

    const sEnergy = approach(this.energy, this.tuning.energy, k, 0.002);
    this.energy = sEnergy[0];
    moving ||= sEnergy[1];

    const sMood = approach(this.mood, this.tuning.mood, k, 0.002);
    this.mood = sMood[0];
    moving ||= sMood[1];

    const sFocus = approach(this.focus, this.tuning.focus, k, 0.002);
    this.focus = sFocus[0];
    moving ||= sFocus[1];

    for (const [id, node] of this.nodes) {
      const dx = node.tx - node.x;
      const dy = node.ty - node.y;
      const dr = node.targetRadius - node.radius;
      const da = node.targetAlpha - node.alpha;
      if (
        Math.abs(dx) > 0.0015 ||
        Math.abs(dy) > 0.0015 ||
        Math.abs(dr) > 0.02 ||
        Math.abs(da) > 0.006
      ) {
        node.x += dx * k;
        node.y += dy * k;
        node.radius += dr * k;
        node.alpha += da * k;
        moving = true;
      } else {
        node.x = node.tx;
        node.y = node.ty;
        node.radius = node.targetRadius;
        node.alpha = node.targetAlpha;
        if (node.removing) this.nodes.delete(id);
      }
    }

    return moving || this.tuning.loading || this.hoverId !== null || this.hoverClusterId !== null;
  }

  hitTest(px: number, py: number): CosmosHover | null {
    const m = cosmosMetrics(this.width, this.height);
    let best: CosmosHover | null = null;
    let bestScore = Number.POSITIVE_INFINITY;

    for (const node of this.nodes.values()) {
      if (node.removing || node.alpha < 0.2) continue;
      const [sx, sy] = projectStarCoords(node.x, node.y, node.star.familiar, this.orbitScale, m);
      const dist = Math.hypot(px - sx, py - sy);
      const limit = node.star.picked ? 18 : 13;
      if (dist > limit) continue;
      const weighted = node.star.picked ? dist * 0.65 : dist;
      if (weighted < bestScore) {
        bestScore = weighted;
        best = { star: node.star, x: sx, y: sy };
      }
    }

    this.hoverId = best?.star.id ?? null;
    return best;
  }

  hitTestCluster(px: number, py: number): CosmosCluster | null {
    const m = cosmosMetrics(this.width, this.height);
    const projected = projectClusters(
      this.clusters,
      this.selectedClusterId,
      this.hoverClusterId,
      m,
    );
    let best: CosmosCluster | null = null;
    let bestDist = Number.POSITIVE_INFINITY;

    for (const item of projected) {
      const dist = Math.hypot(px - item.sx, py - item.sy);
      if (dist <= item.r + 8 && dist < bestDist) {
        bestDist = dist;
        best = item.cluster;
      }
    }

    this.hoverClusterId = best?.id ?? null;
    return best;
  }

  clearHover() {
    this.hoverId = null;
    this.hoverClusterId = null;
  }

  draw(ctx: CanvasRenderingContext2D, nowMs: number, staticMode: boolean) {
    const m = cosmosMetrics(this.width, this.height);
    const items: ProjectedStar[] = [];
    for (const node of this.nodes.values()) {
      if (node.alpha <= 0.01) continue;
      const [sx, sy] = projectStarCoords(node.x, node.y, node.star.familiar, this.orbitScale, m);
      items.push({
        star: node.star,
        sx,
        sy,
        radius: node.radius,
        alpha: node.alpha,
        twinklePhase: node.twinklePhase,
      });
    }
    renderCosmos(ctx, {
      width: this.width,
      height: this.height,
      cx: m.cx,
      cy: m.cy,
      maxR: m.maxR,
      orbitScale: this.orbitScale,
      discovery: this.tuning.discovery,
      popShift: this.popShift,
      energy: this.energy,
      mood: this.mood,
      focus: this.focus,
      seedCount: this.tuning.seedCount,
      loading: this.tuning.loading,
      hoverId: this.hoverId,
      nowMs,
      staticMode,
      palette: this.palette,
      items,
      clusters: projectClusters(this.clusters, this.selectedClusterId, this.hoverClusterId, m),
      avoids: projectAvoids(this.avoidAnchors, m),
    });
  }
}
