import type { RecapData } from '../../../core/gen/rpc';
import { drawPill, fitFontSize, fitText, loadImage, MONO, SANS } from '../canvasPrimitives';
import { type CardLabels, type CardLayout, drawBackdrop, drawChrome } from '../cardChrome';
import { drawTrackMiniList, drawTwinOrb } from './soundTwinHelpers';

export async function renderSoundTwinCard(
  ctx: CanvasRenderingContext2D,
  data: RecapData,
  labels: CardLabels,
  layout: CardLayout,
  isCancelled?: () => boolean,
): Promise<void> {
  const { w, h, pad, hue, isWide, isPortrait4x5, topY, bottomY, contentH, contentW } = layout;
  const twin = data.sound_twin;
  const twinRevealed = Boolean(twin?.is_revealed && twin.name);
  const sharedList = (twin?.shared_tracks ?? []).slice(0, 2);
  const giftList = (twin?.gift_tracks ?? []).slice(0, 2);
  const [twinImg, ...trackImgs] = await Promise.all([
    twinRevealed ? loadImage(twin?.avatar_url) : Promise.resolve(null),
    ...sharedList.map((t) => loadImage(t.artwork_url)),
    ...giftList.map((t) => loadImage(t.artwork_url)),
  ]);
  if (isCancelled?.()) return;

  const sharedImgs = trackImgs.slice(0, sharedList.length);
  const giftImgs = trackImgs.slice(sharedList.length);
  drawBackdrop(ctx, w, h, (hue + 26) % 360, twinImg ?? sharedImgs[0] ?? giftImgs[0]);
  drawChrome(ctx, w, h, data, labels, pad);

  const auraHex = twin?.twin_aura_hex || '#ff6526';
  const hasCustomAura = Boolean(twin?.twin_aura_hex);
  const twinTitle = twinRevealed ? (twin?.name ?? labels.twinAnonName) : labels.twinAnonName;

  if (isWide) {
    const leftW = Math.round(contentW * 0.44);
    const rightX = pad + leftW + 40;
    const rightW = contentW - leftW - 40;

    drawTwinOrb(
      ctx,
      pad + leftW / 2,
      topY + contentH * 0.42,
      260,
      auraHex,
      twinRevealed,
      twinImg,
      hasCustomAura,
    );
    ctx.save();
    ctx.textAlign = 'center';
    ctx.textBaseline = 'top';
    ctx.fillStyle = '#ffffff';
    ctx.font = `900 96px ${SANS}`;
    ctx.fillText(
      twin ? `${twin.similarity_pct}%` : `${data.sonic.diversity_score}`,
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
      drawTrackMiniList(
        ctx,
        labels.twinSharedTitle,
        sharedList,
        sharedImgs,
        rightX,
        cy,
        half,
        boxH,
      );
      drawTrackMiniList(
        ctx,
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
        ctx,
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

  const orbSize = isPortrait4x5 ? 210 : 270;
  const orbCy = topY + (isPortrait4x5 ? 145 : 210);
  drawTwinOrb(ctx, w / 2, orbCy, orbSize, auraHex, twinRevealed, twinImg, hasCustomAura);

  let cy = orbCy + orbSize * 0.62 + (isPortrait4x5 ? 24 : 42);
  ctx.save();
  ctx.textAlign = 'center';
  ctx.textBaseline = 'top';
  ctx.fillStyle = '#ffffff';
  ctx.font = `900 ${isPortrait4x5 ? 88 : 114}px ${SANS}`;
  ctx.fillText(twin ? `${twin.similarity_pct}%` : `${data.sonic.diversity_score}`, w / 2, cy);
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
        drawTrackMiniList(
          ctx,
          labels.twinSharedTitle,
          sharedList,
          sharedImgs,
          pad,
          cy,
          half,
          remainH,
        );
        drawTrackMiniList(
          ctx,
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
        drawTrackMiniList(
          ctx,
          labels.twinSharedTitle,
          sharedList,
          sharedImgs,
          pad,
          cy,
          contentW,
          eachH,
        );
        drawTrackMiniList(
          ctx,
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
        ctx,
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
