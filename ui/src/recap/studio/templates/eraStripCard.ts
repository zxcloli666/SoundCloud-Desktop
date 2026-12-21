import type { RecapData } from '../../../core/gen/rpc';
import {
  drawImageCover,
  fitFontSize,
  fitText,
  loadImage,
  MONO,
  roundRect,
  SANS,
} from '../canvasPrimitives';
import { type CardLabels, type CardLayout, drawBackdrop, drawChrome } from '../cardChrome';

export async function renderEraStripCard(
  ctx: CanvasRenderingContext2D,
  data: RecapData,
  labels: CardLabels,
  layout: CardLayout,
  isCancelled?: () => boolean,
): Promise<void> {
  const { w, h, pad, hue, isWide, topY, bottomY, contentW } = layout;
  const eraMap = new Map(data.eras.map((e) => [e.month, e]));
  const eraImages = await Promise.all(
    Array.from({ length: 12 }, (_, idx) => loadImage(eraMap.get(idx + 1)?.top_track?.artwork_url)),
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
  const pivot = data.sonic.pivot_month?.month;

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
        fitText(ctx, era.top_artist_name || era.top_genre || '-', tileW - 36),
        x + 18,
        y + tileH - (isWide ? 74 : 84),
      );
      if (era.top_track && tileH > 190) {
        ctx.fillStyle = 'rgba(255,255,255,0.7)';
        ctx.font = `500 20px ${SANS}`;
        ctx.fillText(fitText(ctx, era.top_track.title, tileW - 36), x + 18, y + tileH - 52);
      }
      ctx.fillStyle = 'rgba(255,255,255,0.58)';
      ctx.font = `600 18px ${MONO}`;
      ctx.fillText(`${era.minutes}m · ${era.plays}x`, x + 18, y + tileH - 26);
    }
  }
}
