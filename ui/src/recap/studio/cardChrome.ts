import type { RecapCardAspect, RecapData } from '../../core/gen/rpc';
import { isMobileUi } from '../../core/mobile';
import {
  drawImageCover,
  drawPill,
  getGrainPattern,
  MONO,
  roundRect,
  SANS,
} from './canvasPrimitives';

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

export type CardLayout = {
  w: number;
  h: number;
  pad: number;
  hue: number;
  isWide: boolean;
  isPortrait4x5: boolean;
  topY: number;
  bottomY: number;
  contentH: number;
  contentW: number;
};

const DIMS: Record<RecapCardAspect, [number, number]> = {
  story9x16: [1080, 1920],
  portrait4x5: [1080, 1350],
  wide16x9: [1920, 1080],
};

export function cardDimensions(aspect: RecapCardAspect): [number, number] {
  return DIMS[aspect] ?? DIMS.story9x16;
}

export function drawBackdrop(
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

export function drawChrome(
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
  ctx.fillText(data.archetype.dna_code, w - pad, pad + 28);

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
  ctx.fillText(`${isMobileUi() ? 'sc' : 'sc-desktop'} // ${data.year}`, w - pad, footY);
  ctx.restore();
}

export function drawWatermarkYear(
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
