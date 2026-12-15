import type { RecapCardAspect, RecapCardTemplate, RecapData } from '../../core/gen/rpc';
import { imageProxyUrl } from '../../ui';
import { CLUSTER_HEX } from '../palettes';

export type CardLabels = {
  yearLabel: string;
  monograph: string;
  archetypeTitle: string;
  archetypeDesc: string;
  minutes: string;
  plays: string;
  tracks: string;
  artists: string;
  topArtist: string;
  topTrack: string;
  dna: string;
  diversity: string;
  soundTwin: string;
  twinAnonName: string;
  twinSharedTitle: string;
  twinGiftsTitle: string;
  twinClues: string[];
  matchPct: string;
  topPctLabel: (pct: number) => string;
  topListenerBadge: (pct: number) => string;
  erasTitle: string;
  galaxyTitle: string;
  topFiveTitle: string;
  months: string[];
};

const DIMS: Record<RecapCardAspect, [number, number]> = {
  story9x16: [1080, 1920],
  portrait4x5: [1080, 1350],
  wide16x9: [1920, 1080],
};

const SANS = 'system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif';
const MONO = 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace';

let grainCanvasCache: HTMLCanvasElement | null = null;

function getGrainPattern(ctx: CanvasRenderingContext2D): CanvasPattern | null {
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

export function cardDimensions(aspect: RecapCardAspect): [number, number] {
  return DIMS[aspect] ?? DIMS.story9x16;
}

async function loadImage(url: string | null | undefined): Promise<HTMLImageElement | null> {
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

function roundRect(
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

function drawImageCover(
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

function drawCover(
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

function fitText(ctx: CanvasRenderingContext2D, text: string, maxWidth: number): string {
  if (ctx.measureText(text).width <= maxWidth) return text;
  let out = text;
  while (out.length > 2 && ctx.measureText(`${out}...`).width > maxWidth) {
    out = out.slice(0, -1);
  }
  return `${out}...`;
}

function fitFontSize(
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

function wrapLines(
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

function drawPill(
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

function drawGlassBox(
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

function drawBackdrop(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  hue: number,
  ambientImg?: HTMLImageElement | null,
) {
  const base = ctx.createLinearGradient(0, 0, w, h);
  base.addColorStop(0, '#07070c');
  base.addColorStop(0.5, '#0f0e17');
  base.addColorStop(1, '#050508');
  ctx.fillStyle = base;
  ctx.fillRect(0, 0, w, h);

  if (ambientImg) {
    ctx.save();
    ctx.globalAlpha = 0.34;
    if ('filter' in ctx) {
      ctx.filter = 'blur(80px) saturate(1.55) brightness(0.78)';
    }
    drawImageCover(ctx, ambientImg, -80, -80, w + 160, h + 160);
    ctx.restore();
  }

  const bloom1 = ctx.createRadialGradient(
    w * 0.22,
    h * 0.18,
    30,
    w * 0.22,
    h * 0.18,
    Math.max(w, h) * 0.68,
  );
  bloom1.addColorStop(0, `hsla(${hue}, 96%, 56%, 0.42)`);
  bloom1.addColorStop(0.45, `hsla(${hue}, 90%, 44%, 0.14)`);
  bloom1.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = bloom1;
  ctx.fillRect(0, 0, w, h);

  const bloom2 = ctx.createRadialGradient(
    w * 0.84,
    h * 0.82,
    30,
    w * 0.84,
    h * 0.82,
    Math.max(w, h) * 0.62,
  );
  bloom2.addColorStop(0, `hsla(${(hue + 52) % 360}, 88%, 54%, 0.34)`);
  bloom2.addColorStop(0.5, `hsla(${(hue + 52) % 360}, 82%, 40%, 0.1)`);
  bloom2.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = bloom2;
  ctx.fillRect(0, 0, w, h);

  const sheen = ctx.createLinearGradient(0, 0, w, h * 0.6);
  sheen.addColorStop(0, 'rgba(255,255,255,0.06)');
  sheen.addColorStop(0.35, 'rgba(255,255,255,0)');
  sheen.addColorStop(1, 'rgba(0,0,0,0.48)');
  ctx.fillStyle = sheen;
  ctx.fillRect(0, 0, w, h);

  const vignette = ctx.createRadialGradient(
    w * 0.5,
    h * 0.46,
    Math.min(w, h) * 0.25,
    w * 0.5,
    h * 0.5,
    Math.max(w, h) * 0.78,
  );
  vignette.addColorStop(0, 'rgba(0,0,0,0)');
  vignette.addColorStop(1, 'rgba(3,3,7,0.72)');
  ctx.fillStyle = vignette;
  ctx.fillRect(0, 0, w, h);

  const pattern = getGrainPattern(ctx);
  if (pattern) {
    ctx.save();
    ctx.globalAlpha = 0.045;
    ctx.fillStyle = pattern;
    ctx.fillRect(0, 0, w, h);
    ctx.restore();
  }
}

function drawChrome(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  data: RecapData,
  labels: CardLabels,
  pad: number,
) {
  ctx.save();
  const inset = Math.round(pad * 0.48);
  roundRect(ctx, inset, inset, w - inset * 2, h - inset * 2, 34);
  ctx.strokeStyle = 'rgba(255,255,255,0.14)';
  ctx.lineWidth = 1.5;
  ctx.stroke();

  // Registration ticks at inner corners
  const tick = 10;
  ctx.strokeStyle = 'rgba(255,255,255,0.28)';
  ctx.lineWidth = 1.5;
  const corners: ReadonlyArray<readonly [number, number]> = [
    [inset + 26, inset + 26],
    [w - inset - 26, inset + 26],
    [inset + 26, h - inset - 26],
    [w - inset - 26, h - inset - 26],
  ];
  for (const [cx, cy] of corners) {
    ctx.beginPath();
    ctx.moveTo(cx - tick, cy);
    ctx.lineTo(cx + tick, cy);
    ctx.moveTo(cx, cy - tick);
    ctx.lineTo(cx, cy + tick);
    ctx.stroke();
  }

  drawPill(ctx, `SOUNDCLOUD DESKTOP · ${labels.yearLabel.toUpperCase()}`, pad, pad + 6, {
    font: `700 22px ${MONO}`,
    padX: 20,
    height: 44,
    bg: 'rgba(255, 85, 0, 0.16)',
    border: 'rgba(255, 108, 40, 0.5)',
    color: '#ff7a38',
  });

  ctx.textAlign = 'right';
  ctx.textBaseline = 'middle';
  ctx.fillStyle = 'rgba(255,255,255,0.72)';
  ctx.font = `600 23px ${MONO}`;
  ctx.fillText(data.archetype.dnaCode, w - pad, pad + 28);

  const footY = h - pad - 24;
  ctx.beginPath();
  ctx.moveTo(pad, footY - 26);
  ctx.lineTo(w - pad, footY - 26);
  ctx.strokeStyle = 'rgba(255,255,255,0.12)';
  ctx.lineWidth = 1.5;
  ctx.stroke();

  ctx.textAlign = 'left';
  ctx.fillStyle = 'rgba(255,255,255,0.5)';
  ctx.font = `600 20px ${MONO}`;
  ctx.fillText(labels.monograph.toUpperCase(), pad, footY);

  ctx.textAlign = 'right';
  ctx.fillStyle = 'rgba(255,255,255,0.56)';
  ctx.fillText(`sc-desktop // ${data.year}`, w - pad, footY);
  ctx.restore();
}

function drawWatermarkYear(
  ctx: CanvasRenderingContext2D,
  year: number,
  x: number,
  y: number,
  size: number,
  align: CanvasTextAlign = 'center',
) {
  ctx.save();
  ctx.textAlign = align;
  ctx.textBaseline = 'middle';
  ctx.font = `900 ${size}px ${SANS}`;
  const grad = ctx.createLinearGradient(x, y - size * 0.5, x, y + size * 0.5);
  grad.addColorStop(0, 'rgba(255,255,255,0.1)');
  grad.addColorStop(1, 'rgba(255,255,255,0.015)');
  ctx.fillStyle = grad;
  ctx.fillText(String(year), x, y);
  ctx.restore();
}

export async function renderRecapCard(
  canvas: HTMLCanvasElement,
  data: RecapData,
  template: RecapCardTemplate,
  aspect: RecapCardAspect,
  labels: CardLabels,
  isCancelled?: () => boolean,
): Promise<void> {
  const [w, h] = cardDimensions(aspect);
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const pad = Math.round(Math.min(w, h) * 0.072);
  const hue = data.archetype.accentHue || 20;
  const isWide = aspect === 'wide16x9';
  const isPortrait4x5 = aspect === 'portrait4x5';
  const topY = pad + 78;
  const bottomY = h - pad - 66;
  const contentH = bottomY - topY;
  const contentW = w - pad * 2;

  if (template === 'passport') {
    const [cover, avatar] = await Promise.all([
      loadImage(data.topTracks[0]?.artworkUrl),
      loadImage(data.topArtists[0]?.avatarUrl),
    ]);
    if (isCancelled?.()) return;

    drawBackdrop(ctx, w, h, hue, cover ?? avatar);
    drawChrome(ctx, w, h, data, labels, pad);

    if (isWide) {
      const leftW = Math.round(contentW * 0.42);
      const rightX = pad + leftW + 48;
      const rightW = contentW - leftW - 48;

      drawWatermarkYear(ctx, data.year, pad + leftW / 2, topY + contentH * 0.22, 260);
      const artSize = Math.min(430, leftW - 36, contentH - 120);
      const artX = pad + (leftW - artSize) / 2;
      const artY = topY + (contentH - artSize) / 2 + 12;
      drawCover(ctx, cover, artX, artY, artSize, 32, {
        color: `hsla(${hue}, 92%, 48%, 0.45)`,
        blur: 60,
        offsetY: 26,
      });

      if (avatar) {
        const avSize = 128;
        drawCover(
          ctx,
          avatar,
          artX + artSize - avSize + 24,
          artY + artSize - avSize + 24,
          avSize,
          avSize / 2,
          {
            color: 'rgba(0,0,0,0.65)',
            blur: 28,
            offsetY: 10,
          },
        );
      }

      let cy = topY + 26;
      const wideTitleSize = fitFontSize(ctx, labels.archetypeTitle, rightW, 900, 76, 38);
      const titleGrad = ctx.createLinearGradient(rightX, cy, rightX, cy + wideTitleSize + 10);
      titleGrad.addColorStop(0, '#ffffff');
      titleGrad.addColorStop(1, 'rgba(255,214,194,0.86)');
      ctx.fillStyle = titleGrad;
      ctx.font = `900 ${wideTitleSize}px ${SANS}`;
      ctx.textBaseline = 'top';
      ctx.fillText(fitText(ctx, labels.archetypeTitle, rightW), rightX, cy);
      cy += wideTitleSize + 14;

      ctx.fillStyle = 'rgba(255,255,255,0.72)';
      ctx.font = `400 28px ${SANS}`;
      for (const line of wrapLines(ctx, labels.archetypeDesc, rightW, 2)) {
        ctx.fillText(line, rightX, cy);
        cy += 36;
      }
      cy += 18;

      if (data.totals.topListenerPct != null) {
        drawPill(ctx, labels.topListenerBadge(data.totals.topListenerPct), rightX, cy, {
          font: `700 24px ${SANS}`,
          height: 48,
        });
        cy += 68;
      }

      ctx.fillStyle = '#ffffff';
      ctx.font = `900 108px ${SANS}`;
      ctx.fillText(data.totals.minutes.toLocaleString(), rightX, cy);
      const minW = ctx.measureText(data.totals.minutes.toLocaleString()).width;
      ctx.fillStyle = 'rgba(255,255,255,0.56)';
      ctx.font = `700 24px ${MONO}`;
      ctx.fillText(labels.minutes.toUpperCase(), rightX + minW + 18, cy + 72);
      cy += 126;

      drawGlassBox(ctx, rightX, cy, rightW, 118, 22);
      const miniStats: ReadonlyArray<[string, string]> = [
        [labels.plays, data.totals.plays.toLocaleString()],
        [labels.tracks, data.totals.uniqueTracks.toLocaleString()],
        [labels.artists, data.totals.uniqueArtists.toLocaleString()],
      ];
      const colW = rightW / 3;
      miniStats.forEach(([lbl, val], i) => {
        const sx = rightX + i * colW;
        if (i > 0) {
          ctx.beginPath();
          ctx.moveTo(sx, cy + 22);
          ctx.lineTo(sx, cy + 96);
          ctx.strokeStyle = 'rgba(255,255,255,0.12)';
          ctx.lineWidth = 1.5;
          ctx.stroke();
        }
        ctx.fillStyle = '#ffffff';
        ctx.font = `800 40px ${SANS}`;
        ctx.fillText(val, sx + 26, cy + 20);
        ctx.fillStyle = 'rgba(255,255,255,0.55)';
        ctx.font = `600 19px ${MONO}`;
        ctx.fillText(fitText(ctx, lbl.toUpperCase(), colW - 40), sx + 26, cy + 74);
      });
      cy += 140;

      const cardH = Math.min(138, bottomY - cy);
      const halfW = (rightW - 18) / 2;
      if (data.topArtists[0]) {
        const ar = data.topArtists[0];
        drawGlassBox(ctx, rightX, cy, halfW, cardH, 22);
        drawCover(ctx, avatar, rightX + 18, cy + (cardH - 86) / 2, 86, 43);
        ctx.fillStyle = '#ff7a38';
        ctx.font = `700 17px ${MONO}`;
        ctx.fillText(labels.topArtist.toUpperCase(), rightX + 122, cy + 22);
        ctx.fillStyle = '#ffffff';
        const arNameSize = fitFontSize(ctx, ar.name, halfW - 140, 800, 28, 19);
        ctx.font = `800 ${arNameSize}px ${SANS}`;
        ctx.fillText(fitText(ctx, ar.name, halfW - 140), rightX + 122, cy + 50);
        if (ar.topListenerPct != null) {
          ctx.fillStyle = '#ff9d66';
          ctx.font = `700 19px ${MONO}`;
          ctx.fillText(
            fitText(ctx, labels.topPctLabel(ar.topListenerPct), halfW - 140),
            rightX + 122,
            cy + 92,
          );
        }
      }
      if (data.topTracks[0]) {
        const tr = data.topTracks[0];
        const rx = rightX + halfW + 18;
        drawGlassBox(ctx, rx, cy, halfW, cardH, 22);
        drawCover(ctx, cover, rx + 18, cy + (cardH - 86) / 2, 86, 18);
        ctx.fillStyle = '#ff7a38';
        ctx.font = `700 17px ${MONO}`;
        ctx.fillText(labels.topTrack.toUpperCase(), rx + 122, cy + 22);
        ctx.fillStyle = '#ffffff';
        const trNameSize = fitFontSize(ctx, tr.title, halfW - 140, 800, 28, 19);
        ctx.font = `800 ${trNameSize}px ${SANS}`;
        ctx.fillText(fitText(ctx, tr.title, halfW - 140), rx + 122, cy + 50);
        if (tr.topListenerPct != null) {
          ctx.fillStyle = '#ff9d66';
          ctx.font = `700 19px ${MONO}`;
          ctx.fillText(
            fitText(ctx, labels.topPctLabel(tr.topListenerPct), halfW - 140),
            rx + 122,
            cy + 92,
          );
        }
      }
      return;
    }

    // Portrait 9:16 & 4:5 collector's poster
    const artSize = isPortrait4x5 ? 270 : 380;
    const wmY = topY + (isPortrait4x5 ? 115 : 175);
    drawWatermarkYear(ctx, data.year, w / 2, wmY, isPortrait4x5 ? 250 : 330);

    const artX = (w - artSize) / 2;
    const artY = topY + (isPortrait4x5 ? 28 : 66);
    drawCover(ctx, cover, artX, artY, artSize, 32, {
      color: `hsla(${hue}, 94%, 50%, 0.52)`,
      blur: 64,
      offsetY: 28,
    });
    if (avatar) {
      const avSize = isPortrait4x5 ? 92 : 122;
      drawCover(
        ctx,
        avatar,
        artX + artSize - avSize + 20,
        artY + artSize - avSize + 20,
        avSize,
        avSize / 2,
        {
          color: 'rgba(0,0,0,0.7)',
          blur: 28,
          offsetY: 12,
        },
      );
    }

    let cy = artY + artSize + (isPortrait4x5 ? 36 : 56);
    ctx.save();
    ctx.textAlign = 'center';
    ctx.textBaseline = 'top';
    const titleSize = fitFontSize(
      ctx,
      labels.archetypeTitle,
      contentW,
      900,
      isPortrait4x5 ? 64 : 82,
      isPortrait4x5 ? 34 : 40,
    );
    const titleGrad = ctx.createLinearGradient(0, cy, 0, cy + titleSize);
    titleGrad.addColorStop(0, '#ffffff');
    titleGrad.addColorStop(1, 'rgba(255,212,190,0.88)');
    ctx.fillStyle = titleGrad;
    ctx.font = `900 ${titleSize}px ${SANS}`;
    ctx.fillText(fitText(ctx, labels.archetypeTitle, contentW), w / 2, cy);
    cy += titleSize + 10;

    ctx.fillStyle = 'rgba(255,255,255,0.72)';
    ctx.font = `400 ${isPortrait4x5 ? 25 : 29}px ${SANS}`;
    const descLines = wrapLines(ctx, labels.archetypeDesc, contentW - 40, isPortrait4x5 ? 1 : 2);
    for (const line of descLines) {
      ctx.fillText(line, w / 2, cy);
      cy += isPortrait4x5 ? 32 : 38;
    }
    ctx.restore();
    cy += isPortrait4x5 ? 16 : 26;

    if (data.totals.topListenerPct != null) {
      drawPill(ctx, labels.topListenerBadge(data.totals.topListenerPct), w / 2, cy, {
        font: `700 ${isPortrait4x5 ? 22 : 25}px ${SANS}`,
        height: isPortrait4x5 ? 46 : 52,
        align: 'center',
      });
      cy += isPortrait4x5 ? 64 : 78;
    }

    // Hero minutes centerpiece
    ctx.save();
    ctx.textAlign = 'center';
    ctx.textBaseline = 'top';
    const numSize = isPortrait4x5 ? 92 : 128;
    ctx.fillStyle = '#ffffff';
    ctx.font = `900 ${numSize}px ${SANS}`;
    ctx.fillText(data.totals.minutes.toLocaleString(), w / 2, cy);
    cy += numSize - 4;
    ctx.fillStyle = 'rgba(255,255,255,0.56)';
    ctx.font = `700 ${isPortrait4x5 ? 20 : 23}px ${MONO}`;
    ctx.fillText(labels.minutes.toUpperCase(), w / 2, cy);
    ctx.restore();
    cy += isPortrait4x5 ? 42 : 58;

    // Clean 3-column stat bar
    const barH = isPortrait4x5 ? 104 : 124;
    drawGlassBox(ctx, pad, cy, contentW, barH, 24);
    const cols: ReadonlyArray<[string, string]> = [
      [labels.plays, data.totals.plays.toLocaleString()],
      [labels.tracks, data.totals.uniqueTracks.toLocaleString()],
      [labels.artists, data.totals.uniqueArtists.toLocaleString()],
    ];
    const colW = contentW / 3;
    cols.forEach(([lbl, val], i) => {
      const sx = pad + i * colW;
      if (i > 0) {
        ctx.beginPath();
        ctx.moveTo(sx, cy + 20);
        ctx.lineTo(sx, cy + barH - 20);
        ctx.strokeStyle = 'rgba(255,255,255,0.12)';
        ctx.lineWidth = 1.5;
        ctx.stroke();
      }
      ctx.save();
      ctx.textAlign = 'center';
      ctx.textBaseline = 'top';
      ctx.fillStyle = '#ffffff';
      ctx.font = `800 ${isPortrait4x5 ? 36 : 44}px ${SANS}`;
      ctx.fillText(val, sx + colW / 2, cy + (isPortrait4x5 ? 16 : 22));
      ctx.fillStyle = 'rgba(255,255,255,0.54)';
      ctx.font = `600 ${isPortrait4x5 ? 17 : 19}px ${MONO}`;
      ctx.fillText(fitText(ctx, lbl.toUpperCase(), colW - 24), sx + colW / 2, cy + barH - 36);
      ctx.restore();
    });
    cy += barH + (isPortrait4x5 ? 20 : 28);

    // Bottom #1 Artist + #1 Track strip
    const cardH = Math.min(isPortrait4x5 ? 156 : 196, bottomY - cy);
    if (cardH >= 110) {
      const halfW = (contentW - 20) / 2;
      const thumb = Math.min(isPortrait4x5 ? 92 : 116, cardH - 36);
      if (data.topArtists[0]) {
        const ar = data.topArtists[0];
        drawGlassBox(ctx, pad, cy, halfW, cardH, 24);
        drawCover(ctx, avatar, pad + 20, cy + (cardH - thumb) / 2, thumb, thumb / 2);
        const tx = pad + 36 + thumb;
        const tw = halfW - thumb - 52;
        ctx.textBaseline = 'top';
        ctx.fillStyle = '#ff7a38';
        ctx.font = `700 17px ${MONO}`;
        ctx.fillText(fitText(ctx, labels.topArtist.toUpperCase(), tw), tx, cy + 24);
        ctx.fillStyle = '#ffffff';
        const arNameSize = fitFontSize(ctx, ar.name, tw, 800, isPortrait4x5 ? 26 : 31, 19);
        ctx.font = `800 ${arNameSize}px ${SANS}`;
        ctx.fillText(fitText(ctx, ar.name, tw), tx, cy + 52);
        if (ar.topListenerPct != null) {
          ctx.fillStyle = '#ff9c66';
          ctx.font = `700 19px ${MONO}`;
          ctx.fillText(
            fitText(ctx, labels.topPctLabel(ar.topListenerPct), tw),
            tx,
            cy + cardH - 44,
          );
        }
      }
      if (data.topTracks[0]) {
        const tr = data.topTracks[0];
        const rx = pad + halfW + 20;
        drawGlassBox(ctx, rx, cy, halfW, cardH, 24);
        drawCover(ctx, cover, rx + 20, cy + (cardH - thumb) / 2, thumb, 20);
        const tx = rx + 36 + thumb;
        const tw = halfW - thumb - 52;
        ctx.textBaseline = 'top';
        ctx.fillStyle = '#ff7a38';
        ctx.font = `700 17px ${MONO}`;
        ctx.fillText(fitText(ctx, labels.topTrack.toUpperCase(), tw), tx, cy + 24);
        ctx.fillStyle = '#ffffff';
        const trNameSize = fitFontSize(ctx, tr.title, tw, 800, isPortrait4x5 ? 26 : 31, 19);
        ctx.font = `800 ${trNameSize}px ${SANS}`;
        ctx.fillText(fitText(ctx, tr.title, tw), tx, cy + 52);
        if (tr.topListenerPct != null) {
          ctx.fillStyle = '#ff9c66';
          ctx.font = `700 19px ${MONO}`;
          ctx.fillText(
            fitText(ctx, labels.topPctLabel(tr.topListenerPct), tw),
            tx,
            cy + cardH - 44,
          );
        }
      }
    }
    return;
  }

  if (template === 'topFive') {
    const items = data.topTracks.slice(0, 5);
    const covers = await Promise.all(items.map((tr) => loadImage(tr.artworkUrl)));
    if (isCancelled?.()) return;

    drawBackdrop(ctx, w, h, hue, covers[0]);
    drawChrome(ctx, w, h, data, labels, pad);
    drawWatermarkYear(ctx, data.year, w - pad, topY + 70, isWide ? 180 : 210, 'right');

    ctx.textBaseline = 'top';
    ctx.fillStyle = '#ffffff';
    const topFiveSize = fitFontSize(ctx, labels.topFiveTitle, contentW, 900, isWide ? 66 : 74, 36);
    ctx.font = `900 ${topFiveSize}px ${SANS}`;
    ctx.fillText(fitText(ctx, labels.topFiveTitle, contentW), pad, topY + 12);

    const maxPlays = Math.max(1, items[0]?.plays ?? 1);
    const listTop = topY + (isWide ? 106 : 120);
    const availH = bottomY - listTop;

    if (isWide && items[0]) {
      // Wide: Left hero #01 showcase card, Right #02..#05 ranked rows
      const leftW = Math.round(contentW * 0.44);
      const rightX = pad + leftW + 28;
      const rightW = contentW - leftW - 28;
      const hero = items[0];

      drawGlassBox(ctx, pad, listTop, leftW, availH, 28, 'rgba(255, 102, 34, 0.52)');
      const cov = Math.min(280, leftW - 84, availH - 270);
      drawCover(ctx, covers[0] ?? null, pad + (leftW - cov) / 2, listTop + 34, cov, 24, {
        color: 'rgba(255, 85, 0, 0.42)',
        blur: 44,
        offsetY: 20,
      });

      let hy = listTop + cov + 58;
      ctx.save();
      ctx.textAlign = 'center';
      ctx.fillStyle = '#ff7a38';
      ctx.font = `800 26px ${MONO}`;
      ctx.fillText('#01', pad + leftW / 2, hy);
      hy += 36;
      ctx.fillStyle = '#ffffff';
      const heroTitleSize = fitFontSize(ctx, hero.title, leftW - 60, 900, 42, 24);
      ctx.font = `900 ${heroTitleSize}px ${SANS}`;
      ctx.fillText(fitText(ctx, hero.title, leftW - 60), pad + leftW / 2, hy);
      hy += heroTitleSize + 12;
      ctx.fillStyle = 'rgba(255,255,255,0.68)';
      ctx.font = `500 26px ${SANS}`;
      ctx.fillText(fitText(ctx, hero.artistName, leftW - 60), pad + leftW / 2, hy);
      hy += 46;
      const tagText =
        hero.topListenerPct != null
          ? `${labels.topPctLabel(hero.topListenerPct)} · ${hero.plays}x`
          : `${hero.plays}x`;
      drawPill(ctx, tagText, pad + leftW / 2, hy, {
        font: `700 22px ${MONO}`,
        height: 44,
        align: 'center',
      });
      ctx.restore();

      const rest = items.slice(1);
      const gap = 16;
      const rowH = Math.floor(
        (availH - gap * Math.max(0, rest.length - 1)) / Math.max(1, rest.length),
      );
      rest.forEach((tr, idx) => {
        const y = listTop + idx * (rowH + gap);
        drawGlassBox(ctx, rightX, y, rightW, rowH, 22);
        const thumb = Math.min(rowH - 28, 96);
        ctx.fillStyle = 'rgba(255,255,255,0.46)';
        ctx.font = `800 32px ${MONO}`;
        ctx.textBaseline = 'middle';
        ctx.fillText(`0${idx + 2}`, rightX + 26, y + rowH / 2);
        drawCover(ctx, covers[idx + 1] ?? null, rightX + 88, y + (rowH - thumb) / 2, thumb, 14);
        const tx = rightX + 108 + thumb;
        ctx.font = `700 28px ${MONO}`;
        const playsW = Math.ceil(ctx.measureText(`${tr.plays}x`).width);
        let pctW = 0;
        if (tr.topListenerPct != null) {
          ctx.font = `700 21px ${MONO}`;
          pctW = Math.ceil(ctx.measureText(labels.topPctLabel(tr.topListenerPct)).width) + 22;
        }
        const rightReserve = 46 + playsW + pctW;
        const maxTw = Math.max(120, rightW - (108 + thumb) - rightReserve);
        ctx.fillStyle = '#ffffff';
        ctx.font = `700 30px ${SANS}`;
        ctx.fillText(fitText(ctx, tr.title, maxTw), tx, y + rowH / 2 - 16);
        ctx.fillStyle = 'rgba(255,255,255,0.6)';
        ctx.font = `500 22px ${SANS}`;
        ctx.fillText(fitText(ctx, tr.artistName, maxTw), tx, y + rowH / 2 + 18);

        // Proportional meter bar
        const barW = Math.max(40, Math.round((rightW - 140) * (tr.plays / maxPlays)));
        roundRect(ctx, rightX + 88, y + rowH - 8, barW, 4, 2);
        ctx.fillStyle = 'rgba(255, 102, 34, 0.55)';
        ctx.fill();

        ctx.textAlign = 'right';
        if (tr.topListenerPct != null) {
          ctx.fillStyle = '#ff9860';
          ctx.font = `700 21px ${MONO}`;
          ctx.fillText(
            labels.topPctLabel(tr.topListenerPct),
            rightX + rightW - 44 - playsW,
            y + rowH / 2,
          );
        }
        ctx.fillStyle = 'rgba(255,255,255,0.86)';
        ctx.font = `700 28px ${MONO}`;
        ctx.fillText(`${tr.plays}x`, rightX + rightW - 28, y + rowH / 2);
        ctx.textAlign = 'left';
      });
      return;
    }

    // Portrait: Hero #01 spotlight card + 4 magazine rows below
    const heroH = isPortrait4x5 ? 250 : 370;
    const hero = items[0];
    if (hero) {
      drawGlassBox(ctx, pad, listTop, contentW, heroH, 28, 'rgba(255, 102, 34, 0.56)');
      const cov = isPortrait4x5 ? 186 : 268;
      drawCover(ctx, covers[0] ?? null, pad + 32, listTop + (heroH - cov) / 2, cov, 24, {
        color: 'rgba(255, 85, 0, 0.44)',
        blur: 42,
        offsetY: 16,
      });
      const tx = pad + cov + 62;
      const tw = contentW - cov - 92;
      ctx.textBaseline = 'top';
      ctx.fillStyle = '#ff7a38';
      ctx.font = `800 ${isPortrait4x5 ? 26 : 32}px ${MONO}`;
      ctx.fillText('#01', tx, listTop + (isPortrait4x5 ? 30 : 54));

      ctx.fillStyle = '#ffffff';
      ctx.font = `900 ${isPortrait4x5 ? 42 : 52}px ${SANS}`;
      const titleLines = wrapLines(ctx, hero.title, tw, 2);
      let ty = listTop + (isPortrait4x5 ? 66 : 98);
      for (const l of titleLines) {
        ctx.fillText(l, tx, ty);
        ty += isPortrait4x5 ? 48 : 58;
      }
      ctx.fillStyle = 'rgba(255,255,255,0.68)';
      ctx.font = `500 ${isPortrait4x5 ? 24 : 28}px ${SANS}`;
      ctx.fillText(fitText(ctx, hero.artistName, tw), tx, ty + 4);

      const pillY = listTop + heroH - (isPortrait4x5 ? 64 : 84);
      const pillLabel =
        hero.topListenerPct != null
          ? `${labels.topPctLabel(hero.topListenerPct)} · ${hero.plays}x`
          : `${hero.plays}x`;
      drawPill(ctx, pillLabel, tx, pillY, {
        font: `700 ${isPortrait4x5 ? 20 : 23}px ${MONO}`,
        height: isPortrait4x5 ? 42 : 48,
      });
    }

    const rest = items.slice(1);
    const restTop = listTop + heroH + (isPortrait4x5 ? 22 : 34);
    const gap = isPortrait4x5 ? 14 : 22;
    const rowH = Math.min(
      isPortrait4x5 ? 146 : 210,
      Math.floor(
        (bottomY - restTop - gap * Math.max(0, rest.length - 1)) / Math.max(1, rest.length),
      ),
    );
    rest.forEach((tr, idx) => {
      const y = restTop + idx * (rowH + gap);
      drawGlassBox(ctx, pad, y, contentW, rowH, 22);
      const thumb = Math.min(rowH - 30, isPortrait4x5 ? 96 : 126);
      ctx.textBaseline = 'middle';
      ctx.fillStyle = 'rgba(255,255,255,0.44)';
      ctx.font = `800 ${isPortrait4x5 ? 30 : 36}px ${MONO}`;
      ctx.fillText(`0${idx + 2}`, pad + 26, y + rowH / 2);

      drawCover(ctx, covers[idx + 1] ?? null, pad + 92, y + (rowH - thumb) / 2, thumb, 16);
      const tx = pad + 114 + thumb;
      ctx.font = `700 ${isPortrait4x5 ? 26 : 30}px ${MONO}`;
      let rightColW = Math.ceil(ctx.measureText(`${tr.plays}x`).width);
      if (tr.topListenerPct != null) {
        ctx.font = `700 ${isPortrait4x5 ? 20 : 23}px ${MONO}`;
        rightColW = Math.max(
          rightColW,
          Math.ceil(ctx.measureText(labels.topPctLabel(tr.topListenerPct)).width),
        );
      }
      const maxTw = Math.max(120, contentW - (114 + thumb) - rightColW - 48);
      ctx.fillStyle = '#ffffff';
      ctx.font = `700 ${isPortrait4x5 ? 30 : 36}px ${SANS}`;
      ctx.fillText(fitText(ctx, tr.title, maxTw), tx, y + rowH / 2 - 18);
      ctx.fillStyle = 'rgba(255,255,255,0.6)';
      ctx.font = `500 ${isPortrait4x5 ? 22 : 25}px ${SANS}`;
      ctx.fillText(fitText(ctx, tr.artistName, maxTw), tx, y + rowH / 2 + 20);

      const barW = Math.max(48, Math.round((contentW - 140) * (tr.plays / maxPlays)));
      roundRect(ctx, pad + 92, y + rowH - 8, barW, 4, 2);
      ctx.fillStyle = 'rgba(255, 102, 34, 0.55)';
      ctx.fill();

      ctx.textAlign = 'right';
      if (tr.topListenerPct != null) {
        ctx.fillStyle = '#ff9c66';
        ctx.font = `700 ${isPortrait4x5 ? 20 : 23}px ${MONO}`;
        ctx.fillText(labels.topPctLabel(tr.topListenerPct), w - pad - 26, y + rowH / 2 - 18);
      }
      ctx.fillStyle = 'rgba(255,255,255,0.88)';
      ctx.font = `700 ${isPortrait4x5 ? 26 : 30}px ${MONO}`;
      ctx.fillText(
        `${tr.plays}x`,
        w - pad - 26,
        y + rowH / 2 + (tr.topListenerPct != null ? 20 : 0),
      );
      ctx.textAlign = 'left';
    });
    return;
  }

  if (template === 'sonicMap') {
    const cover = await loadImage(data.topTracks[0]?.artworkUrl);
    if (isCancelled?.()) return;

    drawBackdrop(ctx, w, h, (hue + 28) % 360, cover);
    drawChrome(ctx, w, h, data, labels, pad);

    ctx.textBaseline = 'top';
    ctx.fillStyle = '#ffffff';
    const galaxyTitleSize = fitFontSize(
      ctx,
      labels.galaxyTitle,
      contentW,
      900,
      isWide ? 64 : 74,
      36,
    );
    ctx.font = `900 ${galaxyTitleSize}px ${SANS}`;
    ctx.fillText(fitText(ctx, labels.galaxyTitle, contentW), pad, topY + 10);

    drawPill(ctx, labels.diversity, pad, topY + (isWide ? 90 : 100), {
      font: `700 22px ${MONO}`,
      height: 44,
    });

    const clusterColors = new Map<number, string>();
    for (const c of data.sonic.clusters) {
      clusterColors.set(c.id, c.colorHex || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500');
    }

    const cx = w / 2;
    const cy = topY + contentH * (isWide ? 0.54 : 0.52);
    const radius = Math.min(contentW * 0.44, contentH * (isWide ? 0.38 : 0.34));

    // Observatory orbit rings & degree ticks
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

    // Cluster constellation lines
    const byCluster = new Map<
      number,
      Array<{ px: number; py: number; plays: number; title: string }>
    >();
    const maxPlays = Math.max(1, ...data.sonic.galaxy.map((p) => p.plays));
    for (const pt of data.sonic.galaxy) {
      const px = cx + pt.x * radius * 0.92;
      const py = cy - pt.y * radius * 0.92;
      const list = byCluster.get(pt.clusterId) ?? [];
      list.push({ px, py, plays: pt.plays, title: pt.title });
      byCluster.set(pt.clusterId, list);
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

    // Star nodes
    const projected = data.sonic.galaxy.map((pt) => {
      const px = cx + pt.x * radius * 0.92;
      const py = cy - pt.y * radius * 0.92;
      const color =
        clusterColors.get(pt.clusterId) ??
        CLUSTER_HEX[pt.clusterId % CLUSTER_HEX.length] ??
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

    // Top-5 collision-checked star labels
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

    // Legend pills at bottom
    const legendY = bottomY - 56;
    let lx = pad;
    for (const c of data.sonic.clusters.slice(0, 4)) {
      const col = clusterColors.get(c.id) || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500';
      const label = `${c.topGenre || `C${c.id + 1}`} ${c.sharePct}%`;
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
    return;
  }

  if (template === 'eraStrip') {
    const eraMap = new Map(data.eras.map((e) => [e.month, e]));
    const eraImages = await Promise.all(
      Array.from({ length: 12 }, (_, idx) => loadImage(eraMap.get(idx + 1)?.topTrack?.artworkUrl)),
    );
    if (isCancelled?.()) return;

    const firstImg = eraImages.find(Boolean) ?? null;
    drawBackdrop(ctx, w, h, hue, firstImg);
    drawChrome(ctx, w, h, data, labels, pad);

    ctx.textBaseline = 'top';
    ctx.fillStyle = '#ffffff';
    const erasTitleSize = fitFontSize(ctx, labels.erasTitle, contentW, 900, isWide ? 62 : 72, 36);
    ctx.font = `900 ${erasTitleSize}px ${SANS}`;
    ctx.fillText(fitText(ctx, labels.erasTitle, contentW), pad, topY + 8);

    const cols = isWide ? 4 : 3;
    const rows = Math.ceil(12 / cols);
    const gap = isWide ? 18 : 20;
    const gridTop = topY + (isWide ? 96 : 114);
    const tileW = (contentW - gap * (cols - 1)) / cols;
    const tileH = (bottomY - gridTop - gap * (rows - 1)) / rows;
    const pivot = data.sonic.pivotMonth?.month;

    for (let m = 1; m <= 12; m++) {
      const col = (m - 1) % cols;
      const row = Math.floor((m - 1) / cols);
      const x = pad + col * (tileW + gap);
      const y = gridTop + row * (tileH + gap);
      const era = eraMap.get(m);
      const img = eraImages[m - 1] ?? null;
      const isPivot = pivot === m;

      ctx.save();
      roundRect(ctx, x, y, tileW, tileH, 22);
      ctx.clip();
      if (img) {
        drawImageCover(ctx, img, x, y, tileW, tileH);
        const shade = ctx.createLinearGradient(x, y, x, y + tileH);
        shade.addColorStop(0, 'rgba(8, 8, 14, 0.36)');
        shade.addColorStop(0.55, 'rgba(8, 8, 14, 0.68)');
        shade.addColorStop(1, 'rgba(6, 6, 11, 0.95)');
        ctx.fillStyle = shade;
        ctx.fillRect(x, y, tileW, tileH);
      } else {
        ctx.fillStyle = isPivot ? 'rgba(255, 85, 0, 0.2)' : 'rgba(255, 255, 255, 0.055)';
        ctx.fillRect(x, y, tileW, tileH);
      }
      ctx.restore();

      roundRect(ctx, x, y, tileW, tileH, 22);
      ctx.strokeStyle = isPivot ? '#ff6a22' : 'rgba(255,255,255,0.16)';
      ctx.lineWidth = isPivot ? 3.5 : 1.5;
      ctx.stroke();

      // Month badge + frame index
      ctx.textBaseline = 'top';
      ctx.fillStyle = isPivot ? '#ff8444' : 'rgba(255,255,255,0.92)';
      ctx.font = `800 ${isWide ? 20 : 22}px ${MONO}`;
      ctx.fillText((labels.months[m - 1] ?? `M${m}`).toUpperCase(), x + 18, y + 16);

      ctx.textAlign = 'right';
      ctx.fillStyle = 'rgba(255,255,255,0.45)';
      ctx.font = `600 18px ${MONO}`;
      ctx.fillText(String(m).padStart(2, '0'), x + tileW - 18, y + 18);
      ctx.textAlign = 'left';

      if (era) {
        ctx.fillStyle = '#ffffff';
        ctx.font = `800 ${isWide ? 24 : 26}px ${SANS}`;
        ctx.fillText(
          fitText(ctx, era.topArtistName || era.topGenre || '-', tileW - 36),
          x + 18,
          y + tileH - (isWide ? 74 : 84),
        );
        if (era.topTrack && tileH > 190) {
          ctx.fillStyle = 'rgba(255,255,255,0.7)';
          ctx.font = `500 20px ${SANS}`;
          ctx.fillText(fitText(ctx, era.topTrack.title, tileW - 36), x + 18, y + tileH - 52);
        }
        ctx.fillStyle = 'rgba(255,255,255,0.58)';
        ctx.font = `600 18px ${MONO}`;
        ctx.fillText(`${era.minutes}m · ${era.plays}x`, x + 18, y + tileH - 26);
      }
    }
    return;
  }

  // Template 5: Sound Twin (Dual-Orbit Acoustic Poster)
  const twin = data.soundTwin;
  const twinRevealed = Boolean(twin?.isRevealed && twin.name);
  const sharedList = (twin?.sharedTracks ?? []).slice(0, 2);
  const giftList = (twin?.giftTracks ?? []).slice(0, 2);
  const [twinImg, ...trackImgs] = await Promise.all([
    twinRevealed ? loadImage(twin?.avatarUrl) : Promise.resolve(null),
    ...sharedList.map((t) => loadImage(t.artworkUrl)),
    ...giftList.map((t) => loadImage(t.artworkUrl)),
  ]);
  if (isCancelled?.()) return;

  const sharedImgs = trackImgs.slice(0, sharedList.length);
  const giftImgs = trackImgs.slice(sharedList.length);
  drawBackdrop(ctx, w, h, (hue + 26) % 360, twinImg ?? sharedImgs[0] ?? giftImgs[0]);
  drawChrome(ctx, w, h, data, labels, pad);

  const auraHex = twin?.twinAuraHex || '#ff6526';
  const drawOrb = (cx: number, cy: number, size: number) => {
    // Acoustic sonar wave rings
    ctx.save();
    for (const mult of [0.78, 1.02, 1.28]) {
      ctx.beginPath();
      ctx.arc(cx, cy, size * mult, 0, Math.PI * 2);
      ctx.strokeStyle = mult === 0.78 ? `${auraHex}5c` : 'rgba(255, 255, 255, 0.1)';
      ctx.lineWidth = 2;
      ctx.stroke();
    }
    ctx.restore();

    if (twinRevealed && twinImg) {
      drawCover(ctx, twinImg, cx - size / 2, cy - size / 2, size, size / 2, {
        color: `${auraHex}88`,
        blur: 50,
        offsetY: 16,
      });
      if (twin?.twinAuraHex) {
        ctx.save();
        ctx.beginPath();
        ctx.arc(cx, cy, size / 2 + 3, 0, Math.PI * 2);
        ctx.strokeStyle = auraHex;
        ctx.lineWidth = 4;
        ctx.stroke();
        ctx.restore();
      }
      return;
    }

    ctx.save();
    const glow = ctx.createRadialGradient(cx, cy, size * 0.1, cx, cy, size * 0.9);
    glow.addColorStop(0, `${auraHex}8c`);
    glow.addColorStop(0.55, 'rgba(154, 72, 245, 0.25)');
    glow.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.fillStyle = glow;
    ctx.beginPath();
    ctx.arc(cx, cy, size * 0.9, 0, Math.PI * 2);
    ctx.fill();

    const orb = ctx.createRadialGradient(
      cx - size * 0.2,
      cy - size * 0.2,
      size * 0.06,
      cx,
      cy,
      size * 0.52,
    );
    orb.addColorStop(0, '#ffd4b8');
    orb.addColorStop(0.35, auraHex);
    orb.addColorStop(0.75, '#7c3aed');
    orb.addColorStop(1, '#18102c');
    ctx.fillStyle = orb;
    ctx.beginPath();
    ctx.arc(cx, cy, size * 0.5, 0, Math.PI * 2);
    ctx.fill();

    ctx.strokeStyle = 'rgba(255,255,255,0.34)';
    ctx.lineWidth = 3;
    ctx.stroke();

    // Minimalist listener silhouette inside orb
    ctx.strokeStyle = 'rgba(255,255,255,0.92)';
    ctx.lineWidth = Math.max(5, size * 0.032);
    ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.arc(cx, cy - size * 0.09, size * 0.11, 0, Math.PI * 2);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(cx, cy + size * 0.28, size * 0.21, Math.PI * 1.18, Math.PI * 1.82);
    ctx.stroke();
    ctx.restore();
  };

  const drawTrackMiniList = (
    title: string,
    list: typeof sharedList,
    imgs: Array<HTMLImageElement | null>,
    x: number,
    y: number,
    boxW: number,
    boxH: number,
  ) => {
    drawGlassBox(ctx, x, y, boxW, boxH, 24);
    ctx.textBaseline = 'top';
    ctx.fillStyle = '#ff7a38';
    ctx.font = `700 19px ${MONO}`;
    ctx.fillText(fitText(ctx, title.toUpperCase(), boxW - 44), x + 22, y + 20);

    const rowTop = y + 58;
    const rowH = Math.floor((boxH - 76) / Math.max(1, list.length));
    list.forEach((tr, i) => {
      const ry = rowTop + i * rowH;
      const thumb = Math.min(rowH - 18, 72);
      drawCover(ctx, imgs[i] ?? null, x + 22, ry + (rowH - thumb) / 2, thumb, 12);
      const tx = x + 38 + thumb;
      const playBadge = tr.plays && tr.plays > 0 ? `${tr.plays}×` : '';
      let badgeReserve = 0;
      if (playBadge) {
        ctx.save();
        ctx.font = `700 18px ${MONO}`;
        badgeReserve = Math.ceil(ctx.measureText(playBadge).width) + 28;
        ctx.textAlign = 'right';
        ctx.fillStyle = '#ff9c66';
        ctx.fillText(playBadge, x + boxW - 22, ry + (rowH - thumb) / 2 + 12);
        ctx.restore();
      }
      const tw = boxW - thumb - 60 - badgeReserve;
      ctx.fillStyle = '#ffffff';
      ctx.font = `700 24px ${SANS}`;
      ctx.fillText(fitText(ctx, tr.title, tw), tx, ry + (rowH - thumb) / 2 + 8);
      ctx.fillStyle = 'rgba(255,255,255,0.62)';
      ctx.font = `500 20px ${SANS}`;
      ctx.fillText(fitText(ctx, tr.artistName, tw), tx, ry + (rowH - thumb) / 2 + 40);
    });
  };

  const twinTitle = twinRevealed ? (twin?.name ?? labels.twinAnonName) : labels.twinAnonName;

  if (isWide) {
    const leftW = Math.round(contentW * 0.44);
    const rightX = pad + leftW + 40;
    const rightW = contentW - leftW - 40;

    drawOrb(pad + leftW / 2, topY + contentH * 0.42, 260);
    ctx.save();
    ctx.textAlign = 'center';
    ctx.textBaseline = 'top';
    ctx.fillStyle = '#ffffff';
    ctx.font = `900 96px ${SANS}`;
    ctx.fillText(
      twin ? `${twin.similarityPct}%` : `${data.sonic.diversityScore}`,
      pad + leftW / 2,
      topY + contentH * 0.72,
    );
    ctx.restore();

    let cy = topY + 24;
    drawPill(ctx, labels.matchPct, rightX, cy, { font: `700 22px ${MONO}`, height: 46 });
    cy += 64;
    ctx.textBaseline = 'top';
    ctx.fillStyle = '#ffffff';
    const wideTwinSize = fitFontSize(ctx, twinTitle, rightW, 900, 62, 32);
    ctx.font = `900 ${wideTwinSize}px ${SANS}`;
    ctx.fillText(fitText(ctx, twinTitle, rightW), rightX, cy);
    cy += wideTwinSize + 20;

    if (labels.twinClues.length > 0) {
      let cxp = rightX;
      for (const clue of labels.twinClues) {
        const pw = drawPill(ctx, clue, cxp, cy, {
          font: `600 20px ${SANS}`,
          height: 42,
          bg: 'rgba(255,255,255,0.08)',
          border: 'rgba(255,255,255,0.2)',
          color: '#ffffff',
        });
        cxp += pw + 12;
        if (cxp > rightX + rightW - 140) break;
      }
      cy += 68;
    }

    const boxH = Math.min(260, bottomY - cy);
    if (sharedList.length > 0 && giftList.length > 0) {
      const half = (rightW - 18) / 2;
      drawTrackMiniList(labels.twinSharedTitle, sharedList, sharedImgs, rightX, cy, half, boxH);
      drawTrackMiniList(
        labels.twinGiftsTitle,
        giftList,
        giftImgs,
        rightX + half + 18,
        cy,
        half,
        boxH,
      );
    } else if (sharedList.length > 0 || giftList.length > 0) {
      const useShared = sharedList.length > 0;
      drawTrackMiniList(
        useShared ? labels.twinSharedTitle : labels.twinGiftsTitle,
        useShared ? sharedList : giftList,
        useShared ? sharedImgs : giftImgs,
        rightX,
        cy,
        rightW,
        boxH,
      );
    }
    return;
  }

  // Portrait 9:16 & 4:5 Sound Twin Poster
  const orbSize = isPortrait4x5 ? 210 : 270;
  const orbCy = topY + (isPortrait4x5 ? 145 : 210);
  drawOrb(w / 2, orbCy, orbSize);

  let cy = orbCy + orbSize * 0.62 + (isPortrait4x5 ? 24 : 42);
  ctx.save();
  ctx.textAlign = 'center';
  ctx.textBaseline = 'top';
  ctx.fillStyle = '#ffffff';
  ctx.font = `900 ${isPortrait4x5 ? 88 : 114}px ${SANS}`;
  ctx.fillText(twin ? `${twin.similarityPct}%` : `${data.sonic.diversityScore}`, w / 2, cy);
  cy += isPortrait4x5 ? 96 : 122;

  drawPill(ctx, labels.matchPct, w / 2, cy, {
    font: `700 ${isPortrait4x5 ? 21 : 24}px ${MONO}`,
    height: isPortrait4x5 ? 44 : 48,
    align: 'center',
  });
  cy += isPortrait4x5 ? 62 : 74;

  ctx.fillStyle = '#ffffff';
  const portraitTwinSize = fitFontSize(
    ctx,
    twinTitle,
    contentW,
    900,
    isPortrait4x5 ? 46 : 58,
    isPortrait4x5 ? 28 : 32,
  );
  ctx.font = `900 ${portraitTwinSize}px ${SANS}`;
  ctx.fillText(fitText(ctx, twinTitle, contentW), w / 2, cy);
  cy += portraitTwinSize + (isPortrait4x5 ? 16 : 20);
  ctx.restore();

  if (labels.twinClues.length > 0) {
    ctx.font = `600 ${isPortrait4x5 ? 20 : 22}px ${SANS}`;
    const widths = labels.twinClues.map((c) => ctx.measureText(c).width + 44);
    const totalW = widths.reduce((a, b) => a + b, 0) + Math.max(0, widths.length - 1) * 12;
    if (totalW <= contentW) {
      let cxp = (w - totalW) / 2;
      labels.twinClues.forEach((clue, idx) => {
        drawPill(ctx, clue, cxp, cy, {
          font: `600 ${isPortrait4x5 ? 20 : 22}px ${SANS}`,
          height: 44,
          bg: 'rgba(255,255,255,0.08)',
          border: 'rgba(255,255,255,0.2)',
          color: '#ffffff',
        });
        cxp += (widths[idx] ?? 0) + 12;
      });
    } else {
      drawPill(ctx, labels.twinClues.join(' · '), w / 2, cy, {
        font: `600 ${isPortrait4x5 ? 20 : 22}px ${SANS}`,
        height: 44,
        bg: 'rgba(255,255,255,0.08)',
        border: 'rgba(255,255,255,0.2)',
        color: '#ffffff',
        align: 'center',
        maxWidth: contentW,
      });
    }
    cy += isPortrait4x5 ? 62 : 76;
  }

  const remainH = bottomY - cy;
  if (remainH >= 150) {
    if (sharedList.length > 0 && giftList.length > 0) {
      if (isPortrait4x5) {
        const half = (contentW - 18) / 2;
        drawTrackMiniList(labels.twinSharedTitle, sharedList, sharedImgs, pad, cy, half, remainH);
        drawTrackMiniList(
          labels.twinGiftsTitle,
          giftList,
          giftImgs,
          pad + half + 18,
          cy,
          half,
          remainH,
        );
      } else {
        const gap = 22;
        const eachH = Math.min(265, Math.floor((remainH - gap) / 2));
        drawTrackMiniList(labels.twinSharedTitle, sharedList, sharedImgs, pad, cy, contentW, eachH);
        drawTrackMiniList(
          labels.twinGiftsTitle,
          giftList,
          giftImgs,
          pad,
          cy + eachH + gap,
          contentW,
          eachH,
        );
      }
    } else if (sharedList.length > 0 || giftList.length > 0) {
      const useShared = sharedList.length > 0;
      drawTrackMiniList(
        useShared ? labels.twinSharedTitle : labels.twinGiftsTitle,
        useShared ? sharedList : giftList,
        useShared ? sharedImgs : giftImgs,
        pad,
        cy,
        contentW,
        Math.min(300, remainH),
      );
    }
  }
}
