import { imageProxyUrl } from '../../ui';

export const SANS = 'system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif';
export const MONO = 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace';

let grainCanvasCache: HTMLCanvasElement | null = null;

export function getGrainPattern(ctx: CanvasRenderingContext2D): CanvasPattern | null {
  if (typeof document === 'undefined') return null;
  if (!grainCanvasCache) {
    const c = document.createElement('canvas');
    c.width = 128;
    c.height = 128;
    const gctx = c.getContext('2d');
    if (gctx) {
      const img = gctx.createImageData(128, 128);
      let seed = 1337;
      for (let i = 0; i < img.data.length; i += 4) {
        seed = (seed * 1664525 + 1013904223) >>> 0;
        const v = (seed >>> 24) & 255;
        img.data[i] = v;
        img.data[i + 1] = v;
        img.data[i + 2] = v;
        img.data[i + 3] = 255;
      }
      gctx.putImageData(img, 0, 0);
    }
    grainCanvasCache = c;
  }
  return ctx.createPattern(grainCanvasCache, 'repeat');
}

export async function loadImage(url: string | null | undefined): Promise<HTMLImageElement | null> {
  const proxied = imageProxyUrl(url ?? null, 't500x500');
  if (!proxied) return null;
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => resolve(img);
    img.onerror = () => resolve(null);
    img.src = proxied;
  });
}

export function roundRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
) {
  const radius = Math.max(0, Math.min(r, w / 2, h / 2));
  ctx.beginPath();
  ctx.moveTo(x + radius, y);
  ctx.arcTo(x + w, y, x + w, y + h, radius);
  ctx.arcTo(x + w, y + h, x, y + h, radius);
  ctx.arcTo(x, y + h, x, y, radius);
  ctx.arcTo(x, y, x + w, y, radius);
  ctx.closePath();
}

export function drawImageCover(
  ctx: CanvasRenderingContext2D,
  img: HTMLImageElement,
  x: number,
  y: number,
  w: number,
  h: number,
) {
  const iw = img.naturalWidth || img.width || 1;
  const ih = img.naturalHeight || img.height || 1;
  const scale = Math.max(w / iw, h / ih);
  const sw = w / scale;
  const sh = h / scale;
  const sx = (iw - sw) / 2;
  const sy = (ih - sh) / 2;
  ctx.drawImage(img, sx, sy, sw, sh, x, y, w, h);
}

export function drawCover(
  ctx: CanvasRenderingContext2D,
  img: HTMLImageElement | null,
  x: number,
  y: number,
  size: number,
  radius: number,
  shadow?: { color: string; blur: number; offsetY?: number },
) {
  if (shadow) {
    ctx.save();
    roundRect(ctx, x, y, size, size, radius);
    ctx.shadowColor = shadow.color;
    ctx.shadowBlur = shadow.blur;
    ctx.shadowOffsetY = shadow.offsetY ?? 18;
    ctx.fillStyle = '#09090e';
    ctx.fill();
    ctx.restore();
  }
  ctx.save();
  roundRect(ctx, x, y, size, size, radius);
  ctx.clip();
  if (img) {
    drawImageCover(ctx, img, x, y, size, size);
  } else {
    const g = ctx.createLinearGradient(x, y, x + size, y + size);
    g.addColorStop(0, 'rgba(255,255,255,0.14)');
    g.addColorStop(1, 'rgba(255,255,255,0.04)');
    ctx.fillStyle = g;
    ctx.fillRect(x, y, size, size);
  }
  ctx.restore();

  ctx.save();
  roundRect(ctx, x + 1, y + 1, size - 2, size - 2, radius);
  ctx.strokeStyle = 'rgba(255,255,255,0.22)';
  ctx.lineWidth = 2;
  ctx.stroke();
  ctx.restore();
}

export function fitText(ctx: CanvasRenderingContext2D, text: string, maxWidth: number): string {
  if (ctx.measureText(text).width <= maxWidth) return text;
  let out = text;
  while (out.length > 2 && ctx.measureText(`${out}...`).width > maxWidth) {
    out = out.slice(0, -1);
  }
  return `${out}...`;
}

export function fitFontSize(
  ctx: CanvasRenderingContext2D,
  text: string,
  maxWidth: number,
  weight: number,
  maxSize: number,
  minSize: number,
  family = SANS,
): number {
  ctx.font = `${weight} ${maxSize}px ${family}`;
  const measured = ctx.measureText(text).width;
  if (measured <= maxWidth || measured <= 0) return maxSize;
  let size = Math.max(minSize, Math.min(maxSize, Math.floor(maxSize * (maxWidth / measured))));
  ctx.font = `${weight} ${size}px ${family}`;
  while (size > minSize && ctx.measureText(text).width > maxWidth) {
    size -= 1;
    ctx.font = `${weight} ${size}px ${family}`;
  }
  return size;
}

export function wrapLines(
  ctx: CanvasRenderingContext2D,
  text: string,
  maxWidth: number,
  maxLines: number,
): string[] {
  const words = text.split(/\s+/).filter(Boolean);
  if (words.length === 0) return [];
  const lines: string[] = [];
  let cur = words[0] ?? '';
  for (let i = 1; i < words.length; i++) {
    const next = `${cur} ${words[i]}`;
    if (ctx.measureText(next).width <= maxWidth) {
      cur = next;
    } else {
      lines.push(cur);
      cur = words[i] ?? '';
      if (lines.length === maxLines - 1) {
        const rest = [cur, ...words.slice(i + 1)].join(' ');
        lines.push(fitText(ctx, rest, maxWidth));
        return lines;
      }
    }
  }
  lines.push(fitText(ctx, cur, maxWidth));
  return lines.slice(0, maxLines);
}

export function drawPill(
  ctx: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  opts: {
    font: string;
    padX?: number;
    height?: number;
    bg?: string;
    border?: string;
    color?: string;
    align?: 'left' | 'center';
    maxWidth?: number;
  },
): number {
  ctx.save();
  ctx.font = opts.font;
  const padX = opts.padX ?? 24;
  const height = opts.height ?? 50;
  const label = opts.maxWidth ? fitText(ctx, text, opts.maxWidth - padX * 2) : text;
  const w = ctx.measureText(label).width + padX * 2;
  const drawX = opts.align === 'center' ? x - w / 2 : x;

  roundRect(ctx, drawX, y, w, height, height / 2);
  ctx.fillStyle = opts.bg ?? 'rgba(255, 85, 0, 0.2)';
  ctx.fill();
  ctx.strokeStyle = opts.border ?? 'rgba(255, 118, 52, 0.62)';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = opts.color ?? '#ff8a4c';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText(label, drawX + w / 2, y + height / 2 + 1);
  ctx.restore();
  return w;
}

export function drawGlassBox(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
  accent?: string,
) {
  ctx.save();
  roundRect(ctx, x, y, w, h, r);
  const fill = ctx.createLinearGradient(x, y, x, y + h);
  fill.addColorStop(0, accent ? 'rgba(255, 102, 34, 0.18)' : 'rgba(255, 255, 255, 0.085)');
  fill.addColorStop(1, 'rgba(12, 12, 18, 0.56)');
  ctx.fillStyle = fill;
  ctx.fill();

  ctx.strokeStyle = accent ?? 'rgba(255, 255, 255, 0.14)';
  ctx.lineWidth = accent ? 2.2 : 1.5;
  ctx.stroke();

  ctx.beginPath();
  ctx.moveTo(x + r, y + 1.5);
  ctx.lineTo(x + w - r, y + 1.5);
  ctx.strokeStyle = 'rgba(255, 255, 255, 0.18)';
  ctx.lineWidth = 1.5;
  ctx.stroke();
  ctx.restore();
}
