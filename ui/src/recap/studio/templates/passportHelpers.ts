import { drawCover, drawGlassBox, fitFontSize, fitText, MONO, SANS } from '../canvasPrimitives';

export type HighlightCardOpts = {
  x: number;
  y: number;
  w: number;
  h: number;
  radius: number;
  thumb: number;
  thumbRadius: number;
  padX: number;
  txOffset: number;
  tw: number;
  labelY: number;
  nameY: number;
  pctY: number;
  nameMax: number;
  pctColor: string;
  fitLabel: boolean;
  img: HTMLImageElement | null;
  label: string;
  name: string;
  topListenerPct: number | null | undefined;
  topPctLabel: (pct: number) => string;
};

export function drawHighlightCard(ctx: CanvasRenderingContext2D, opts: HighlightCardOpts) {
  drawGlassBox(ctx, opts.x, opts.y, opts.w, opts.h, opts.radius);
  drawCover(
    ctx,
    opts.img,
    opts.x + opts.padX,
    opts.y + (opts.h - opts.thumb) / 2,
    opts.thumb,
    opts.thumbRadius,
  );
  const tx = opts.x + opts.txOffset;
  ctx.fillStyle = '#ff7a38';
  ctx.font = `700 17px ${MONO}`;
  const labelText = opts.fitLabel
    ? fitText(ctx, opts.label.toUpperCase(), opts.tw)
    : opts.label.toUpperCase();
  ctx.fillText(labelText, tx, opts.labelY);
  ctx.fillStyle = '#ffffff';
  const nameSize = fitFontSize(ctx, opts.name, opts.tw, 800, opts.nameMax, 19);
  ctx.font = `800 ${nameSize}px ${SANS}`;
  ctx.fillText(fitText(ctx, opts.name, opts.tw), tx, opts.nameY);
  if (opts.topListenerPct != null) {
    ctx.fillStyle = opts.pctColor;
    ctx.font = `700 19px ${MONO}`;
    ctx.fillText(fitText(ctx, opts.topPctLabel(opts.topListenerPct), opts.tw), tx, opts.pctY);
  }
}

export function drawPassportStatBar(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  radius: number,
  stats: ReadonlyArray<[string, string]>,
  centered: boolean,
  valSize: number,
  lblSize: number,
  valY: number,
  lblY: number,
) {
  drawGlassBox(ctx, x, y, w, h, radius);
  const colW = w / 3;
  stats.forEach(([lbl, val], i) => {
    const sx = x + i * colW;
    if (i > 0) {
      ctx.beginPath();
      ctx.moveTo(sx, y + (centered ? 20 : 22));
      ctx.lineTo(sx, y + (centered ? h - 20 : 96));
      ctx.strokeStyle = 'rgba(255,255,255,0.12)';
      ctx.lineWidth = 1.5;
      ctx.stroke();
    }
    if (centered) {
      ctx.save();
      ctx.textAlign = 'center';
      ctx.textBaseline = 'top';
      ctx.fillStyle = '#ffffff';
      ctx.font = `800 ${valSize}px ${SANS}`;
      ctx.fillText(val, sx + colW / 2, valY);
      ctx.fillStyle = 'rgba(255,255,255,0.54)';
      ctx.font = `600 ${lblSize}px ${MONO}`;
      ctx.fillText(fitText(ctx, lbl.toUpperCase(), colW - 24), sx + colW / 2, lblY);
      ctx.restore();
    } else {
      ctx.fillStyle = '#ffffff';
      ctx.font = `800 ${valSize}px ${SANS}`;
      ctx.fillText(val, sx + 26, valY);
      ctx.fillStyle = 'rgba(255,255,255,0.55)';
      ctx.font = `600 ${lblSize}px ${MONO}`;
      ctx.fillText(fitText(ctx, lbl.toUpperCase(), colW - 40), sx + 26, lblY);
    }
  });
}
