import { type CosmosPalette, rgba } from './cosmosTheme';
import type { CosmosAnchor, CosmosCluster } from './types';

export type ProjectedCluster = {
  cluster: CosmosCluster;
  sx: number;
  sy: number;
  r: number;
  selected: boolean;
  hovered: boolean;
};

export type ProjectedAvoid = {
  anchor: CosmosAnchor;
  sx: number;
  sy: number;
};

export function drawClusters(
  ctx: CanvasRenderingContext2D,
  clusters: ReadonlyArray<ProjectedCluster>,
  width: number,
  height: number,
  palette: CosmosPalette,
) {
  if (clusters.length === 0) return;

  for (const item of clusters) {
    const rgb = palette.clusterColors[Math.abs(item.cluster.id) % palette.clusterColors.length]!;
    const active = item.selected;
    const hover = item.hovered;
    const nebulaR = item.r * (active ? 1.85 : 1.55);
    const nebulaAlpha = palette.light
      ? active
        ? 0.24
        : hover
          ? 0.18
          : 0.12
      : active
        ? 0.28
        : hover
          ? 0.2
          : 0.13;

    const grad = ctx.createRadialGradient(item.sx, item.sy, 2, item.sx, item.sy, nebulaR);
    grad.addColorStop(0, rgba(rgb, nebulaAlpha));
    grad.addColorStop(0.55, rgba(rgb, nebulaAlpha * 0.4));
    grad.addColorStop(1, rgba(rgb, 0));
    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.arc(item.sx, item.sy, nebulaR, 0, Math.PI * 2);
    ctx.fill();

    ctx.save();
    ctx.strokeStyle = rgba(rgb, active ? 0.9 : hover ? 0.65 : 0.34);
    ctx.lineWidth = active ? 1.6 : 1;
    if (!active) ctx.setLineDash([4, 4]);
    ctx.beginPath();
    ctx.arc(item.sx, item.sy, item.r, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();

    const label = item.cluster.label.trim();
    if (!label) continue;

    ctx.save();
    ctx.font = active ? '600 10.5px system-ui, sans-serif' : '500 10px system-ui, sans-serif';
    const textW = Math.min(116, ctx.measureText(label).width);
    const padX = 6;
    const pillW = textW + padX * 2;
    const pillH = 16;
    const lx = Math.max(8 + pillW / 2, Math.min(width - 8 - pillW / 2, item.sx));
    const preferredY = item.sy + item.r + 11;
    const ly = preferredY + pillH / 2 > height - 34 ? item.sy - item.r - 11 : preferredY;

    ctx.fillStyle = palette.clusterPillBg;
    drawRoundedRect(ctx, lx - pillW / 2, ly - pillH / 2, pillW, pillH, 8);
    ctx.fill();

    if (active) {
      ctx.strokeStyle = rgba(rgb, 0.72);
      ctx.lineWidth = 1;
      ctx.stroke();
    }

    ctx.fillStyle = active ? palette.clusterLabelActive : palette.clusterLabel;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(label, lx, ly + 0.5, 116);
    ctx.restore();
  }
}

export function drawAvoidAnchors(
  ctx: CanvasRenderingContext2D,
  avoids: ReadonlyArray<ProjectedAvoid>,
  palette: CosmosPalette,
  pulse: number,
) {
  if (avoids.length === 0) return;

  for (const item of avoids) {
    const auraR = 12.5 + pulse * 1.6;
    const glow = ctx.createRadialGradient(item.sx, item.sy, 1, item.sx, item.sy, auraR * 1.7);
    glow.addColorStop(0, rgba(palette.avoidGlow, palette.light ? 0.34 : 0.42));
    glow.addColorStop(0.6, rgba(palette.avoidGlow, 0.1));
    glow.addColorStop(1, rgba(palette.avoidGlow, 0));
    ctx.fillStyle = glow;
    ctx.beginPath();
    ctx.arc(item.sx, item.sy, auraR * 1.7, 0, Math.PI * 2);
    ctx.fill();

    ctx.save();
    ctx.strokeStyle = rgba(palette.avoidGlow, palette.light ? 0.55 : 0.62);
    ctx.lineWidth = 1.1;
    ctx.setLineDash([3, 3]);
    ctx.beginPath();
    ctx.arc(item.sx, item.sy, auraR, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();

    ctx.fillStyle = palette.avoidCore;
    ctx.beginPath();
    ctx.arc(item.sx, item.sy, 3.8, 0, Math.PI * 2);
    ctx.fill();

    ctx.strokeStyle = palette.light ? 'rgba(255, 255, 255, 0.9)' : '#ffffff';
    ctx.lineWidth = 1.1;
    ctx.beginPath();
    ctx.moveTo(item.sx - 2, item.sy);
    ctx.lineTo(item.sx + 2, item.sy);
    ctx.stroke();
  }
}

function drawRoundedRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
}
