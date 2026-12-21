import type { RecapData } from '../../../core/gen/rpc';
import { CLUSTER_HEX } from '../../palettes';
import {
  drawPill,
  fitFontSize,
  fitText,
  loadImage,
  MONO,
  roundRect,
  SANS,
} from '../canvasPrimitives';
import { type CardLabels, type CardLayout, drawBackdrop, drawChrome } from '../cardChrome';

export async function renderSonicMapCard(
  ctx: CanvasRenderingContext2D,
  data: RecapData,
  labels: CardLabels,
  layout: CardLayout,
  isCancelled?: () => boolean,
): Promise<void> {
  const { w, h, pad, hue, isWide, topY, bottomY, contentH, contentW } = layout;
  const cover = await loadImage(data.top_tracks[0]?.artwork_url);
  if (isCancelled?.()) return;

  drawBackdrop(ctx, w, h, (hue + 28) % 360, cover);
  drawChrome(ctx, w, h, data, labels, pad);

  ctx.textBaseline = 'top';
  ctx.fillStyle = '#ffffff';
  const galaxyTitleSize = fitFontSize(ctx, labels.galaxyTitle, contentW, 900, isWide ? 64 : 74, 36);
  ctx.font = `900 ${galaxyTitleSize}px ${SANS}`;
  ctx.fillText(fitText(ctx, labels.galaxyTitle, contentW), pad, topY + 10);

  drawPill(ctx, labels.diversity, pad, topY + (isWide ? 90 : 100), {
    font: `700 22px ${MONO}`,
    height: 44,
  });

  const clusterColors = new Map<number, string>();
  for (const c of data.sonic.clusters) {
    clusterColors.set(c.id, c.color_hex || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500');
  }

  const cx = w / 2;
  const cy = topY + contentH * (isWide ? 0.54 : 0.52);
  const radius = Math.min(contentW * 0.44, contentH * (isWide ? 0.38 : 0.34));

  ctx.save();
  for (const [m, dashed] of [
    [0.32, false],
    [0.64, true],
    [0.92, false],
    [1.04, true],
  ] as const) {
    ctx.setLineDash(dashed ? [6, 10] : []);
    ctx.strokeStyle = m === 1.04 ? 'rgba(255,255,255,0.08)' : 'rgba(255,255,255,0.13)';
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.arc(cx, cy, radius * m, 0, Math.PI * 2);
    ctx.stroke();
  }
  ctx.setLineDash([]);
  ctx.strokeStyle = 'rgba(255,255,255,0.09)';
  ctx.beginPath();
  ctx.moveTo(cx - radius * 1.12, cy);
  ctx.lineTo(cx + radius * 1.12, cy);
  ctx.moveTo(cx, cy - radius * 1.12);
  ctx.lineTo(cx, cy + radius * 1.12);
  ctx.stroke();

  for (let deg = 0; deg < 360; deg += 15) {
    const a = (deg * Math.PI) / 180;
    const inner = radius * (deg % 90 === 0 ? 0.98 : 1.01);
    const outer = radius * 1.06;
    ctx.beginPath();
    ctx.moveTo(cx + Math.cos(a) * inner, cy + Math.sin(a) * inner);
    ctx.lineTo(cx + Math.cos(a) * outer, cy + Math.sin(a) * outer);
    ctx.strokeStyle = deg % 90 === 0 ? 'rgba(255,255,255,0.34)' : 'rgba(255,255,255,0.14)';
    ctx.stroke();
  }
  ctx.restore();

  const byCluster = new Map<
    number,
    Array<{ px: number; py: number; plays: number; title: string }>
  >();
  const maxPlays = Math.max(1, ...data.sonic.galaxy.map((p) => p.plays));
  for (const pt of data.sonic.galaxy) {
    const px = cx + pt.x * radius * 0.92;
    const py = cy - pt.y * radius * 0.92;
    const list = byCluster.get(pt.cluster_id) ?? [];
    list.push({ px, py, plays: pt.plays, title: pt.title });
    byCluster.set(pt.cluster_id, list);
  }

  for (const [cid, pts] of byCluster.entries()) {
    if (pts.length < 2) continue;
    const color = clusterColors.get(cid) ?? CLUSTER_HEX[cid % CLUSTER_HEX.length] ?? '#ff5500';
    const sorted = [...pts].sort((a, b) => b.plays - a.plays).slice(0, 6);
    ctx.save();
    ctx.strokeStyle = `${color}40`;
    ctx.lineWidth = 1.8;
    ctx.beginPath();
    sorted.forEach((p, idx) => {
      if (idx === 0) ctx.moveTo(p.px, p.py);
      else ctx.lineTo(p.px, p.py);
    });
    ctx.stroke();
    ctx.restore();
  }

  const projected = data.sonic.galaxy.map((pt) => {
    const px = cx + pt.x * radius * 0.92;
    const py = cy - pt.y * radius * 0.92;
    const color =
      clusterColors.get(pt.cluster_id) ??
      CLUSTER_HEX[pt.cluster_id % CLUSTER_HEX.length] ??
      '#ff5500';
    const r = 7 + Math.sqrt(pt.plays / maxPlays) * 20;
    const g = ctx.createRadialGradient(px, py, 1, px, py, r * 2.8);
    g.addColorStop(0, `${color}99`);
    g.addColorStop(0.45, `${color}38`);
    g.addColorStop(1, `${color}00`);
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(px, py, r * 2.8, 0, Math.PI * 2);
    ctx.fill();

    ctx.beginPath();
    ctx.arc(px, py, r, 0, Math.PI * 2);
    ctx.fillStyle = color;
    ctx.fill();

    ctx.beginPath();
    ctx.arc(px, py, Math.max(2.5, r * 0.34), 0, Math.PI * 2);
    ctx.fillStyle = '#ffffff';
    ctx.fill();
    return { pt, px, py, r };
  });

  const topNodes = [...projected].sort((a, b) => b.pt.plays - a.pt.plays).slice(0, 5);
  const placed: Array<{ x: number; y: number; w: number; h: number }> = [];
  ctx.font = `600 21px ${SANS}`;
  ctx.textBaseline = 'middle';
  for (const item of topNodes) {
    const label = fitText(ctx, item.pt.title, 220);
    const lw = ctx.measureText(label).width + 18;
    const lh = 30;
    const lx = item.px + item.r + 14;
    const ly = item.py - lh / 2;
    if (lx + lw > w - pad) continue;
    const hit = placed.some(
      (b) => lx < b.x + b.w + 8 && lx + lw + 8 > b.x && ly < b.y + b.h + 6 && ly + lh + 6 > b.y,
    );
    if (hit) continue;
    placed.push({ x: lx, y: ly, w: lw, h: lh });
    roundRect(ctx, lx, ly, lw, lh, 10);
    ctx.fillStyle = 'rgba(8, 8, 14, 0.78)';
    ctx.fill();
    ctx.strokeStyle = 'rgba(255,255,255,0.16)';
    ctx.lineWidth = 1.2;
    ctx.stroke();
    ctx.fillStyle = 'rgba(255,255,255,0.92)';
    ctx.fillText(label, lx + 9, item.py + 1);
  }

  const legendY = bottomY - 56;
  let lx = pad;
  for (const c of data.sonic.clusters.slice(0, 4)) {
    const col = clusterColors.get(c.id) || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500';
    const label = `${c.top_genre || `C${c.id + 1}`} ${c.share_pct}%`;
    ctx.font = `600 22px ${SANS}`;
    const pillW = ctx.measureText(label).width + 54;
    if (lx + pillW > w - pad) break;
    roundRect(ctx, lx, legendY, pillW, 44, 22);
    ctx.fillStyle = 'rgba(255,255,255,0.08)';
    ctx.fill();
    ctx.strokeStyle = `${col}88`;
    ctx.lineWidth = 1.6;
    ctx.stroke();
    ctx.fillStyle = col;
    ctx.beginPath();
    ctx.arc(lx + 22, legendY + 22, 7, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = '#ffffff';
    ctx.textBaseline = 'middle';
    ctx.fillText(label, lx + 38, legendY + 23);
    lx += pillW + 14;
  }
}
