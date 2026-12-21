import type { RecapData } from '../../../core/gen/rpc';
import { drawCover, drawGlassBox, fitText, MONO, SANS } from '../canvasPrimitives';

export type TwinTrackList = NonNullable<RecapData['sound_twin']>['shared_tracks'];

export function drawTwinOrb(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  size: number,
  auraHex: string,
  twinRevealed: boolean,
  twinImg: HTMLImageElement | null,
  hasCustomAura: boolean,
) {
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
    if (hasCustomAura) {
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
}

export function drawTrackMiniList(
  ctx: CanvasRenderingContext2D,
  title: string,
  list: TwinTrackList,
  imgs: Array<HTMLImageElement | null>,
  x: number,
  y: number,
  boxW: number,
  boxH: number,
) {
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
    ctx.fillText(fitText(ctx, tr.artist_name, tw), tx, ry + (rowH - thumb) / 2 + 40);
  });
}
