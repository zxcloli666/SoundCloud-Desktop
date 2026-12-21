import type { RecapGalaxyPoint } from '../../core/gen/rpc';
import {
  type CanvasSize,
  type ProjectedPoint,
  projectGalaxyPoints,
  type ViewTransform,
  worldToScreen,
} from './galaxyMath';

export type DrawGalaxyParams = {
  canvas: HTMLCanvasElement;
  size: CanvasSize;
  transform: ViewTransform;
  points: RecapGalaxyPoint[];
  hoveredUrn: string | null;
  playingUrn: string | null;
  clusterColor: (id: number) => string;
};

function drawGrid(
  ctx: CanvasRenderingContext2D,
  center: { sx: number; sy: number },
  unitR: number,
  gridStroke: string,
): void {
  ctx.strokeStyle = gridStroke;
  ctx.lineWidth = 1;
  for (const rMul of [0.35, 0.68, 1.0]) {
    ctx.beginPath();
    ctx.arc(center.sx, center.sy, unitR * rMul, 0, Math.PI * 2);
    ctx.stroke();
  }
  ctx.beginPath();
  ctx.moveTo(center.sx - unitR * 1.08, center.sy);
  ctx.lineTo(center.sx + unitR * 1.08, center.sy);
  ctx.moveTo(center.sx, center.sy - unitR * 1.08);
  ctx.lineTo(center.sx, center.sy + unitR * 1.08);
  ctx.stroke();
}

function drawClusterGlows(
  ctx: CanvasRenderingContext2D,
  points: RecapGalaxyPoint[],
  size: CanvasSize,
  transform: ViewTransform,
  unitR: number,
  clusterColor: (id: number) => string,
): void {
  const groups = new Map<number, { sx: number; sy: number; count: number }>();
  for (const pt of points) {
    const p = worldToScreen(pt.x, pt.y, size, transform);
    const acc = groups.get(pt.cluster_id) ?? { sx: 0, sy: 0, count: 0 };
    acc.sx += p.sx;
    acc.sy += p.sy;
    acc.count += 1;
    groups.set(pt.cluster_id, acc);
  }

  for (const [cid, acc] of groups) {
    const cx = acc.sx / acc.count;
    const cy = acc.sy / acc.count;
    const color = clusterColor(cid);
    const radius = Math.max(70, unitR * 0.48);
    const grad = ctx.createRadialGradient(cx, cy, 4, cx, cy, radius);
    grad.addColorStop(0, `${color}30`);
    grad.addColorStop(1, `${color}00`);
    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, Math.PI * 2);
    ctx.fill();
  }
}

function drawPoints(
  ctx: CanvasRenderingContext2D,
  projected: ProjectedPoint[],
  size: CanvasSize,
  isLight: boolean,
): void {
  for (const item of projected) {
    const { sx, sy, baseR, isHover, isPlay, color } = item;
    if (sx < -24 || sx > size.w + 24 || sy < -24 || sy > size.h + 24) continue;
    if (isHover || isPlay) {
      ctx.beginPath();
      ctx.arc(sx, sy, baseR + 7, 0, Math.PI * 2);
      ctx.strokeStyle = isPlay ? (isLight ? '#111111' : '#ffffff') : color;
      ctx.lineWidth = 1.8;
      ctx.stroke();
    }

    ctx.beginPath();
    ctx.arc(sx, sy, isHover ? baseR + 2 : baseR, 0, Math.PI * 2);
    ctx.fillStyle = color;
    ctx.globalAlpha = isHover || isPlay ? 1 : 0.84;
    ctx.fill();
    ctx.globalAlpha = 1;
  }
}

function drawLabels(
  ctx: CanvasRenderingContext2D,
  canvas: HTMLCanvasElement,
  projected: ProjectedPoint[],
  size: CanvasSize,
  isLight: boolean,
  textMuted: string,
): void {
  const placed: Array<{ x: number; y: number; w: number; h: number }> = [];
  const fontFamily = getComputedStyle(canvas).fontFamily || 'system-ui, sans-serif';
  ctx.font = `500 11px ${fontFamily}`;

  for (const item of projected) {
    const { pt, sx, sy, weight, baseR, isHover, isPlay } = item;
    if (sx < -24 || sx > size.w + 24 || sy < -24 || sy > size.h + 24) continue;
    if (!(weight > 0.62 || isHover || isPlay)) continue;
    const label = pt.title.slice(0, 22);
    const lw = ctx.measureText(label).width;
    const lx = sx + baseR + 6;
    const ly = sy - 8;
    const lh = 15;
    if (lx + lw > size.w - 8) continue;
    const collides =
      !isHover &&
      !isPlay &&
      placed.some(
        (b) => lx < b.x + b.w + 6 && lx + lw + 6 > b.x && ly < b.y + b.h + 3 && ly + lh + 3 > b.y,
      );
    if (collides) continue;
    placed.push({ x: lx, y: ly, w: lw, h: lh });
    ctx.fillStyle = isHover || isPlay ? (isLight ? '#111' : '#fff') : textMuted;
    ctx.fillText(label, lx, sy + 4);
  }
}

export function drawGalaxyCanvas({
  canvas,
  size,
  transform,
  points,
  hoveredUrn,
  playingUrn,
  clusterColor,
}: DrawGalaxyParams): void {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const dpr = Math.min(2, window.devicePixelRatio || 1);
  const { w, h } = size;
  if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
    canvas.width = Math.max(1, Math.round(w * dpr));
    canvas.height = Math.max(1, Math.round(h * dpr));
  }

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, w, h);

  const isLight = document.documentElement.dataset.scheme === 'white';
  const gridStroke = isLight ? 'rgba(18, 18, 22, 0.08)' : 'rgba(255, 255, 255, 0.08)';
  const textMuted = isLight ? 'rgba(18, 18, 22, 0.42)' : 'rgba(255, 255, 255, 0.42)';

  const center = worldToScreen(0, 0, size, transform);
  const unitR = Math.min(w, h) * 0.41 * transform.scale;

  drawGrid(ctx, center, unitR, gridStroke);
  drawClusterGlows(ctx, points, size, transform, unitR, clusterColor);
  const projected = projectGalaxyPoints(
    points,
    size,
    transform,
    hoveredUrn,
    playingUrn,
    clusterColor,
  );
  drawPoints(ctx, projected, size, isLight);
  drawLabels(ctx, canvas, projected, size, isLight, textMuted);
}
