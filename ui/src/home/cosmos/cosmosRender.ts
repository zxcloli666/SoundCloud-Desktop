import {
  drawAvoidAnchors,
  drawClusters,
  type ProjectedAvoid,
  type ProjectedCluster,
} from './cosmosOverlays';
import { type CosmosPalette, mixRgb, rgba } from './cosmosTheme';
import type { CosmosStar } from './types';

export type ProjectedStar = {
  star: CosmosStar;
  sx: number;
  sy: number;
  radius: number;
  alpha: number;
  twinklePhase: number;
};

export type RenderFrame = {
  width: number;
  height: number;
  cx: number;
  cy: number;
  maxR: number;
  orbitScale: number;
  discovery: number;
  popShift: number;
  energy: number;
  mood: number;
  focus: number;
  seedCount: number;
  loading: boolean;
  hoverId: string | null;
  nowMs: number;
  staticMode: boolean;
  palette: CosmosPalette;
  items: ReadonlyArray<ProjectedStar>;
  clusters: ReadonlyArray<ProjectedCluster>;
  avoids: ReadonlyArray<ProjectedAvoid>;
};

export function renderCosmos(ctx: CanvasRenderingContext2D, f: RenderFrame) {
  const pulse = f.staticMode ? 0 : Math.sin(f.nowMs * 0.0024) * 0.5 + 0.5;
  drawBackdrop(ctx, f, pulse);
  drawClusters(ctx, f.clusters, f.width, f.height, f.palette);
  drawOrbits(ctx, f);
  drawConstellation(ctx, f);
  drawPickedRays(ctx, f);
  drawAvoidAnchors(ctx, f.avoids, f.palette, pulse);
  drawStars(ctx, f);
  drawCore(ctx, f, pulse);
}

function drawBackdrop(ctx: CanvasRenderingContext2D, f: RenderFrame, pulse: number) {
  const { palette: p, width: w, height: h, cx, cy, maxR, energy, mood } = f;
  const bg = ctx.createRadialGradient(cx, cy, maxR * 0.05, cx, cy, Math.max(w, h) * 0.72);
  bg.addColorStop(0, p.bgInner);
  bg.addColorStop(0.56, p.bgMid);
  bg.addColorStop(1, p.bgOuter);
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, w, h);

  const energyBoost = 0.8 + energy * 0.45;
  const coreHaze = ctx.createRadialGradient(
    cx,
    cy,
    4,
    cx,
    cy,
    maxR * (0.68 + energy * 0.14 + pulse * 0.08),
  );
  coreHaze.addColorStop(0, rgba(p.accent, (p.light ? 0.15 : 0.19) * energyBoost));
  coreHaze.addColorStop(0.55, rgba(p.accent, (p.light ? 0.045 : 0.06) * energyBoost));
  coreHaze.addColorStop(1, rgba(p.accent, 0));
  ctx.fillStyle = coreHaze;
  ctx.fillRect(0, 0, w, h);

  const moodTint =
    mood < 0.5
      ? mixRgb(p.moodCool, p.discoverGlow, mood * 2)
      : mixRgb(p.discoverGlow, p.moodWarm, (mood - 0.5) * 2);
  const moodSecondary =
    mood < 0.5
      ? mixRgb(p.moodCool, p.discoverViolet, mood * 2)
      : mixRgb(p.discoverViolet, p.moodWarm, (mood - 0.5) * 2);

  const discAlpha = (p.light ? 0.11 : 0.15) * (0.55 + f.discovery * 0.75);
  const nebula = ctx.createRadialGradient(
    cx + maxR * 0.36,
    cy - maxR * 0.28,
    8,
    cx + maxR * 0.2,
    cy - maxR * 0.16,
    maxR * 1.15,
  );
  nebula.addColorStop(0, rgba(moodTint, discAlpha));
  nebula.addColorStop(0.5, rgba(moodSecondary, discAlpha * 0.55));
  nebula.addColorStop(1, rgba(moodSecondary, 0));
  ctx.fillStyle = nebula;
  ctx.fillRect(0, 0, w, h);
}

function drawOrbits(ctx: CanvasRenderingContext2D, f: RenderFrame) {
  const { palette: p, cx, cy, maxR, orbitScale, focus } = f;
  const focusScale = 0.84 + focus * 0.32;
  ctx.save();
  ctx.strokeStyle = p.ring;
  ctx.lineWidth = 1;
  for (const ratio of [0.29, 0.59, 0.89]) {
    const r = Math.min(maxR * 0.98, maxR * ratio * (0.92 + orbitScale * 0.08) * focusScale);
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, Math.PI * 2);
    ctx.stroke();
  }
  ctx.strokeStyle = p.axis;
  for (let i = 0; i < 12; i += 1) {
    const angle = (i * Math.PI) / 6;
    const inner = i % 3 === 0 ? maxR * 0.22 : maxR * 0.83;
    const outer = maxR * 0.94;
    ctx.beginPath();
    ctx.moveTo(cx + Math.cos(angle) * inner, cy + Math.sin(angle) * inner);
    ctx.lineTo(cx + Math.cos(angle) * outer, cy + Math.sin(angle) * outer);
    ctx.stroke();
  }
  ctx.restore();
}

function drawConstellation(ctx: CanvasRenderingContext2D, f: RenderFrame) {
  const bg = f.items.filter((item) => !item.star.picked);
  const maxDist = f.maxR * 0.42;
  ctx.save();
  ctx.lineWidth = 0.8;
  for (let i = 0; i < bg.length; i += 1) {
    const a = bg[i]!;
    let links = 0;
    for (let j = i + 1; j < bg.length && links < 2; j += 1) {
      const b = bg[j]!;
      const d = Math.hypot(a.sx - b.sx, a.sy - b.sy);
      if (d < maxDist) {
        const fade = (1 - d / maxDist) * Math.min(a.alpha, b.alpha);
        ctx.strokeStyle = f.palette.edge;
        ctx.globalAlpha = fade * 0.85;
        ctx.beginPath();
        ctx.moveTo(a.sx, a.sy);
        ctx.lineTo(b.sx, b.sy);
        ctx.stroke();
        links += 1;
      }
    }
  }
  ctx.restore();
}

function drawPickedRays(ctx: CanvasRenderingContext2D, f: RenderFrame) {
  const { palette: p, cx, cy, hoverId } = f;
  ctx.save();
  for (const item of f.items) {
    if (!item.star.picked) continue;
    const hovered = hoverId === item.star.id;
    const rgb = item.star.familiar ? p.familiarGlow : p.discoverGlow;
    const grad = ctx.createLinearGradient(cx, cy, item.sx, item.sy);
    grad.addColorStop(0, rgba(p.accent, (hovered ? 0.44 : 0.22) * item.alpha));
    grad.addColorStop(1, rgba(rgb, (hovered ? 0.84 : 0.48) * item.alpha));
    ctx.strokeStyle = grad;
    ctx.lineWidth = hovered ? 1.8 : 1.1;
    ctx.beginPath();
    ctx.moveTo(cx, cy);
    ctx.lineTo(item.sx, item.sy);
    ctx.stroke();
  }
  ctx.restore();
}

function drawStars(ctx: CanvasRenderingContext2D, f: RenderFrame) {
  const { palette: p, hoverId, nowMs, staticMode, popShift, energy } = f;
  const energyGlow = 0.86 + energy * 0.3;
  const ordered = [...f.items].sort((a, b) => Number(a.star.picked) - Number(b.star.picked));
  for (const item of ordered) {
    const hovered = hoverId === item.star.id;
    const picked = item.star.picked;
    const twinkle = staticMode ? 1 : 0.9 + Math.sin(nowMs * 0.002 + item.twinklePhase) * 0.1;
    const lum = Math.max(0.6, Math.min(1.35, (1 + popShift * 0.2) * energyGlow));
    const rgb = item.star.familiar ? p.familiarGlow : p.discoverGlow;
    const r = item.radius * (hovered ? 1.32 : 1) * (0.94 + energy * 0.14);

    const haloR = r * (picked ? 4.4 : 2.8) * (0.92 + energy * 0.2);
    const halo = ctx.createRadialGradient(item.sx, item.sy, 0.5, item.sx, item.sy, haloR);
    halo.addColorStop(0, rgba(rgb, Math.min(1, (picked ? 0.55 : 0.34) * item.alpha * lum)));
    halo.addColorStop(1, rgba(rgb, 0));
    ctx.fillStyle = halo;
    ctx.beginPath();
    ctx.arc(item.sx, item.sy, haloR, 0, Math.PI * 2);
    ctx.fill();

    ctx.save();
    ctx.globalAlpha = Math.min(1, item.alpha * twinkle);
    ctx.fillStyle = item.star.familiar ? p.familiarCore : p.discoverCore;
    ctx.beginPath();
    ctx.arc(item.sx, item.sy, r, 0, Math.PI * 2);
    ctx.fill();

    if (picked || hovered) {
      ctx.fillStyle = p.light ? 'rgba(255, 255, 255, 0.85)' : '#ffffff';
      ctx.beginPath();
      ctx.arc(item.sx, item.sy, r * 0.44, 0, Math.PI * 2);
      ctx.fill();
    }

    if (hovered) {
      ctx.strokeStyle = rgba(rgb, 0.85);
      ctx.lineWidth = 1.4;
      ctx.beginPath();
      ctx.arc(item.sx, item.sy, r + 4.5, 0, Math.PI * 2);
      ctx.stroke();
    }
    ctx.restore();
  }
}

function drawCore(ctx: CanvasRenderingContext2D, f: RenderFrame, pulse: number) {
  const { palette: p, cx, cy, loading, seedCount, energy } = f;
  const coreR = 6.6 + energy * 1.8 + pulse * 1.6 + (loading ? 1.4 : 0);
  const glow = ctx.createRadialGradient(cx, cy, 1, cx, cy, coreR * (3.9 + energy * 0.8));
  glow.addColorStop(0, rgba(p.accent, Math.min(1, (p.light ? 0.48 : 0.62) + energy * 0.14)));
  glow.addColorStop(0.5, rgba(p.accent, p.light ? 0.14 : 0.18));
  glow.addColorStop(1, rgba(p.accent, 0));
  ctx.fillStyle = glow;
  ctx.beginPath();
  ctx.arc(cx, cy, coreR * (3.9 + energy * 0.8), 0, Math.PI * 2);
  ctx.fill();

  ctx.strokeStyle = p.coreRing;
  ctx.lineWidth = 1.2;
  ctx.beginPath();
  ctx.arc(cx, cy, coreR + 5.5, 0, Math.PI * 2);
  ctx.stroke();

  ctx.fillStyle = `rgb(${p.accent[0]}, ${p.accent[1]}, ${p.accent[2]})`;
  ctx.beginPath();
  ctx.arc(cx, cy, coreR * 0.72, 0, Math.PI * 2);
  ctx.fill();

  ctx.fillStyle = '#ffffff';
  ctx.beginPath();
  ctx.arc(cx, cy, coreR * 0.3, 0, Math.PI * 2);
  ctx.fill();

  const seeds = Math.min(5, Math.max(0, seedCount));
  for (let i = 0; i < seeds; i += 1) {
    const a = -Math.PI / 2 + (i * Math.PI * 2) / seeds;
    const sx = cx + Math.cos(a) * (coreR + 11.5);
    const sy = cy + Math.sin(a) * (coreR + 11.5);
    ctx.fillStyle = p.light ? '#1e1b2e' : '#ffffff';
    ctx.beginPath();
    ctx.arc(sx, sy, 2.3, 0, Math.PI * 2);
    ctx.fill();
  }
}
