import { type ProjectedStar, renderCosmos } from './cosmosRender';
import { type CosmosPalette, readCosmosPalette } from './cosmosTheme';
import type { CosmosStar } from './types';

export type CosmosTuning = {
  discovery: number;
  popularity: number;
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

function hashPhase(key: string): number {
  let h = 0;
  for (let i = 0; i < key.length; i += 1) {
    h = (h * 31 + key.charCodeAt(i)) | 0;
  }
  return ((h >>> 0) % 628) / 100;
}

export class CosmosSimulation {
  private nodes = new Map<string, StarNode>();
  private tuning: CosmosTuning = { discovery: 0.5, popularity: 0.5, seedCount: 0, loading: false };
  private orbitScale = 1;
  private targetOrbitScale = 1;
  private popShift = 0;
  private targetPopShift = 0;
  private hoverId: string | null = null;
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
      if (!node.removing) {
        node.targetRadius = this.radiusFor(node.star);
      }
    }
  }

  setStars(stars: ReadonlyArray<CosmosStar>) {
    const incoming = new Set<string>();
    for (const star of stars) {
      incoming.add(star.id);
      const existing = this.nodes.get(star.id);
      const targetRadius = this.radiusFor(star);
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

    const dOrbit = this.targetOrbitScale - this.orbitScale;
    if (Math.abs(dOrbit) > 0.0015) {
      this.orbitScale += dOrbit * k;
      moving = true;
    } else {
      this.orbitScale = this.targetOrbitScale;
    }

    const dPop = this.targetPopShift - this.popShift;
    if (Math.abs(dPop) > 0.002) {
      this.popShift += dPop * k;
      moving = true;
    } else {
      this.popShift = this.targetPopShift;
    }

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

    return moving || this.tuning.loading || this.hoverId !== null;
  }

  hitTest(px: number, py: number): CosmosHover | null {
    const { cx, cy, maxR } = this.metrics();
    let best: CosmosHover | null = null;
    let bestScore = Number.POSITIVE_INFINITY;

    for (const node of this.nodes.values()) {
      if (node.removing || node.alpha < 0.2) continue;
      const [sx, sy] = this.project(node, cx, cy, maxR);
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

  clearHover() {
    this.hoverId = null;
  }

  draw(ctx: CanvasRenderingContext2D, nowMs: number, staticMode: boolean) {
    const { cx, cy, maxR } = this.metrics();
    const items: ProjectedStar[] = [];
    for (const node of this.nodes.values()) {
      if (node.alpha <= 0.01) continue;
      const [sx, sy] = this.project(node, cx, cy, maxR);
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
      cx,
      cy,
      maxR,
      orbitScale: this.orbitScale,
      discovery: this.tuning.discovery,
      popShift: this.popShift,
      seedCount: this.tuning.seedCount,
      loading: this.tuning.loading,
      hoverId: this.hoverId,
      nowMs,
      staticMode,
      palette: this.palette,
      items,
    });
  }

  private metrics() {
    const cx = this.width * 0.5;
    const cy = this.height * 0.5;
    const maxR = Math.max(48, Math.min(this.width, this.height) * 0.43);
    return { cx, cy, maxR };
  }

  private project(node: StarNode, cx: number, cy: number, maxR: number): [number, number] {
    const radial = Math.hypot(node.x, node.y);
    const orbitBoost = node.star.familiar ? 0.84 + this.orbitScale * 0.14 : this.orbitScale;
    const clamped = radial > 0.0001 ? Math.min(0.96, radial * orbitBoost) / radial : 1;
    return [cx + node.x * clamped * maxR, cy + node.y * clamped * maxR];
  }

  private radiusFor(star: CosmosStar): number {
    const plays = star.play_count ?? 0;
    const logPop = plays > 0 ? Math.min(1, Math.log10(plays + 10) / 7) : 0.35;
    const popGain = this.targetPopShift * (logPop - 0.5) * 1.4;
    const base = star.picked ? 5.2 : 2.55;
    return Math.max(1.8, base + logPop * (star.picked ? 1.8 : 1.0) + popGain);
  }
}
