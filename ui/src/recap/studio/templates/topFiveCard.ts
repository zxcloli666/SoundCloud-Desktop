import type { RecapData } from '../../../core/gen/rpc';
import {
  drawCover,
  drawGlassBox,
  drawPill,
  fitFontSize,
  fitText,
  loadImage,
  MONO,
  roundRect,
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

export async function renderTopFiveCard(
  ctx: CanvasRenderingContext2D,
  data: RecapData,
  labels: CardLabels,
  layout: CardLayout,
  isCancelled?: () => boolean,
): Promise<void> {
  const { w, h, pad, hue, isWide, isPortrait4x5, topY, bottomY, contentW } = layout;
  const items = data.top_tracks.slice(0, 5);
  const covers = await Promise.all(items.map((tr) => loadImage(tr.artwork_url)));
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
    ctx.fillText(fitText(ctx, hero.artist_name, leftW - 60), pad + leftW / 2, hy);
    hy += 46;
    const tagText =
      hero.top_listener_pct != null
        ? `${labels.topPctLabel(hero.top_listener_pct)} · ${hero.plays}x`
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
      if (tr.top_listener_pct != null) {
        ctx.font = `700 21px ${MONO}`;
        pctW = Math.ceil(ctx.measureText(labels.topPctLabel(tr.top_listener_pct)).width) + 22;
      }
      const rightReserve = 46 + playsW + pctW;
      const maxTw = Math.max(120, rightW - (108 + thumb) - rightReserve);
      ctx.fillStyle = '#ffffff';
      ctx.font = `700 30px ${SANS}`;
      ctx.fillText(fitText(ctx, tr.title, maxTw), tx, y + rowH / 2 - 16);
      ctx.fillStyle = 'rgba(255,255,255,0.6)';
      ctx.font = `500 22px ${SANS}`;
      ctx.fillText(fitText(ctx, tr.artist_name, maxTw), tx, y + rowH / 2 + 18);

      const barW = Math.max(40, Math.round((rightW - 140) * (tr.plays / maxPlays)));
      roundRect(ctx, rightX + 88, y + rowH - 8, barW, 4, 2);
      ctx.fillStyle = 'rgba(255, 102, 34, 0.55)';
      ctx.fill();

      ctx.textAlign = 'right';
      if (tr.top_listener_pct != null) {
        ctx.fillStyle = '#ff9860';
        ctx.font = `700 21px ${MONO}`;
        ctx.fillText(
          labels.topPctLabel(tr.top_listener_pct),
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
    ctx.fillText(fitText(ctx, hero.artist_name, tw), tx, ty + 4);

    const pillY = listTop + heroH - (isPortrait4x5 ? 64 : 84);
    const pillLabel =
      hero.top_listener_pct != null
        ? `${labels.topPctLabel(hero.top_listener_pct)} · ${hero.plays}x`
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
    Math.floor((bottomY - restTop - gap * Math.max(0, rest.length - 1)) / Math.max(1, rest.length)),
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
    if (tr.top_listener_pct != null) {
      ctx.font = `700 ${isPortrait4x5 ? 20 : 23}px ${MONO}`;
      rightColW = Math.max(
        rightColW,
        Math.ceil(ctx.measureText(labels.topPctLabel(tr.top_listener_pct)).width),
      );
    }
    const maxTw = Math.max(120, contentW - (114 + thumb) - rightColW - 48);
    ctx.fillStyle = '#ffffff';
    ctx.font = `700 ${isPortrait4x5 ? 30 : 36}px ${SANS}`;
    ctx.fillText(fitText(ctx, tr.title, maxTw), tx, y + rowH / 2 - 18);
    ctx.fillStyle = 'rgba(255,255,255,0.6)';
    ctx.font = `500 ${isPortrait4x5 ? 22 : 25}px ${SANS}`;
    ctx.fillText(fitText(ctx, tr.artist_name, maxTw), tx, y + rowH / 2 + 20);

    const barW = Math.max(48, Math.round((contentW - 140) * (tr.plays / maxPlays)));
    roundRect(ctx, pad + 92, y + rowH - 8, barW, 4, 2);
    ctx.fillStyle = 'rgba(255, 102, 34, 0.55)';
    ctx.fill();

    ctx.textAlign = 'right';
    if (tr.top_listener_pct != null) {
      ctx.fillStyle = '#ff9c66';
      ctx.font = `700 ${isPortrait4x5 ? 20 : 23}px ${MONO}`;
      ctx.fillText(labels.topPctLabel(tr.top_listener_pct), w - pad - 26, y + rowH / 2 - 18);
    }
    ctx.fillStyle = 'rgba(255,255,255,0.88)';
    ctx.font = `700 ${isPortrait4x5 ? 26 : 30}px ${MONO}`;
    ctx.fillText(
      `${tr.plays}x`,
      w - pad - 26,
      y + rowH / 2 + (tr.top_listener_pct != null ? 20 : 0),
    );
    ctx.textAlign = 'left';
  });
}
