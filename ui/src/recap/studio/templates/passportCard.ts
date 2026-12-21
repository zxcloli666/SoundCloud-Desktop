import type { RecapData } from '../../../core/gen/rpc';
import {
  drawCover,
  drawPill,
  fitFontSize,
  fitText,
  loadImage,
  MONO,
  SANS,
  wrapLines,
} from '../canvasPrimitives';
import {
  type CardLabels,
  type CardLayout,
  drawBackdrop,
  drawChrome,
  drawWatermarkYear,
} from '../cardChrome';
import { drawHighlightCard, drawPassportStatBar } from './passportHelpers';

function renderPassportWide(
  ctx: CanvasRenderingContext2D,
  data: RecapData,
  labels: CardLabels,
  layout: CardLayout,
  cover: HTMLImageElement | null,
  avatar: HTMLImageElement | null,
) {
  const { pad, hue, topY, bottomY, contentH, contentW } = layout;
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

  if (data.totals.top_listener_pct != null) {
    drawPill(ctx, labels.topListenerBadge(data.totals.top_listener_pct), rightX, cy, {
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

  drawPassportStatBar(
    ctx,
    rightX,
    cy,
    rightW,
    118,
    22,
    [
      [labels.plays, data.totals.plays.toLocaleString()],
      [labels.tracks, data.totals.unique_tracks.toLocaleString()],
      [labels.artists, data.totals.unique_artists.toLocaleString()],
    ],
    false,
    40,
    19,
    cy + 20,
    cy + 74,
  );
  cy += 140;

  const cardH = Math.min(138, bottomY - cy);
  const halfW = (rightW - 18) / 2;
  if (data.top_artists[0]) {
    const ar = data.top_artists[0];
    drawHighlightCard(ctx, {
      x: rightX,
      y: cy,
      w: halfW,
      h: cardH,
      radius: 22,
      thumb: 86,
      thumbRadius: 43,
      padX: 18,
      txOffset: 122,
      tw: halfW - 140,
      labelY: cy + 22,
      nameY: cy + 50,
      pctY: cy + 92,
      nameMax: 28,
      pctColor: '#ff9d66',
      fitLabel: false,
      img: avatar,
      label: labels.topArtist,
      name: ar.name,
      topListenerPct: ar.top_listener_pct,
      topPctLabel: labels.topPctLabel,
    });
  }
  if (data.top_tracks[0]) {
    const tr = data.top_tracks[0];
    drawHighlightCard(ctx, {
      x: rightX + halfW + 18,
      y: cy,
      w: halfW,
      h: cardH,
      radius: 22,
      thumb: 86,
      thumbRadius: 18,
      padX: 18,
      txOffset: 122,
      tw: halfW - 140,
      labelY: cy + 22,
      nameY: cy + 50,
      pctY: cy + 92,
      nameMax: 28,
      pctColor: '#ff9d66',
      fitLabel: false,
      img: cover,
      label: labels.topTrack,
      name: tr.title,
      topListenerPct: tr.top_listener_pct,
      topPctLabel: labels.topPctLabel,
    });
  }
}

function renderPassportPortrait(
  ctx: CanvasRenderingContext2D,
  data: RecapData,
  labels: CardLabels,
  layout: CardLayout,
  cover: HTMLImageElement | null,
  avatar: HTMLImageElement | null,
) {
  const { w, pad, hue, isPortrait4x5, topY, bottomY, contentW } = layout;
  const artSize = isPortrait4x5 ? 270 : 380;
  drawWatermarkYear(
    ctx,
    data.year,
    w / 2,
    topY + (isPortrait4x5 ? 115 : 175),
    isPortrait4x5 ? 250 : 330,
  );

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
  for (const line of wrapLines(ctx, labels.archetypeDesc, contentW - 40, isPortrait4x5 ? 1 : 2)) {
    ctx.fillText(line, w / 2, cy);
    cy += isPortrait4x5 ? 32 : 38;
  }
  ctx.restore();
  cy += isPortrait4x5 ? 16 : 26;

  if (data.totals.top_listener_pct != null) {
    drawPill(ctx, labels.topListenerBadge(data.totals.top_listener_pct), w / 2, cy, {
      font: `700 ${isPortrait4x5 ? 22 : 25}px ${SANS}`,
      height: isPortrait4x5 ? 46 : 52,
      align: 'center',
    });
    cy += isPortrait4x5 ? 64 : 78;
  }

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

  const barH = isPortrait4x5 ? 104 : 124;
  drawPassportStatBar(
    ctx,
    pad,
    cy,
    contentW,
    barH,
    24,
    [
      [labels.plays, data.totals.plays.toLocaleString()],
      [labels.tracks, data.totals.unique_tracks.toLocaleString()],
      [labels.artists, data.totals.unique_artists.toLocaleString()],
    ],
    true,
    isPortrait4x5 ? 36 : 44,
    isPortrait4x5 ? 17 : 19,
    cy + (isPortrait4x5 ? 16 : 22),
    cy + barH - 36,
  );
  cy += barH + (isPortrait4x5 ? 20 : 28);

  const cardH = Math.min(isPortrait4x5 ? 156 : 196, bottomY - cy);
  if (cardH >= 110) {
    const halfW = (contentW - 20) / 2;
    const thumb = Math.min(isPortrait4x5 ? 92 : 116, cardH - 36);
    const tw = halfW - thumb - 52;
    if (data.top_artists[0]) {
      const ar = data.top_artists[0];
      drawHighlightCard(ctx, {
        x: pad,
        y: cy,
        w: halfW,
        h: cardH,
        radius: 24,
        thumb,
        thumbRadius: thumb / 2,
        padX: 20,
        txOffset: 36 + thumb,
        tw,
        labelY: cy + 24,
        nameY: cy + 52,
        pctY: cy + cardH - 44,
        nameMax: isPortrait4x5 ? 26 : 31,
        pctColor: '#ff9c66',
        fitLabel: true,
        img: avatar,
        label: labels.topArtist,
        name: ar.name,
        topListenerPct: ar.top_listener_pct,
        topPctLabel: labels.topPctLabel,
      });
    }
    if (data.top_tracks[0]) {
      const tr = data.top_tracks[0];
      drawHighlightCard(ctx, {
        x: pad + halfW + 20,
        y: cy,
        w: halfW,
        h: cardH,
        radius: 24,
        thumb,
        thumbRadius: 20,
        padX: 20,
        txOffset: 36 + thumb,
        tw,
        labelY: cy + 24,
        nameY: cy + 52,
        pctY: cy + cardH - 44,
        nameMax: isPortrait4x5 ? 26 : 31,
        pctColor: '#ff9c66',
        fitLabel: true,
        img: cover,
        label: labels.topTrack,
        name: tr.title,
        topListenerPct: tr.top_listener_pct,
        topPctLabel: labels.topPctLabel,
      });
    }
  }
}

export async function renderPassportCard(
  ctx: CanvasRenderingContext2D,
  data: RecapData,
  labels: CardLabels,
  layout: CardLayout,
  isCancelled?: () => boolean,
): Promise<void> {
  const [cover, avatar] = await Promise.all([
    loadImage(data.top_tracks[0]?.artwork_url),
    loadImage(data.top_artists[0]?.avatar_url),
  ]);
  if (isCancelled?.()) return;

  drawBackdrop(ctx, layout.w, layout.h, layout.hue, cover ?? avatar);
  drawChrome(ctx, layout.w, layout.h, data, labels, layout.pad);

  if (layout.isWide) {
    renderPassportWide(ctx, data, labels, layout, cover, avatar);
  } else {
    renderPassportPortrait(ctx, data, labels, layout, cover, avatar);
  }
}
