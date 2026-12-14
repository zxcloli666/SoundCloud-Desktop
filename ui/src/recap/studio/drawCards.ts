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
  twinClues: string[];
  matchPct: string;
  topPctLabel: (pct: number) => string;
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
  const radius = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.moveTo(x + radius, y);
  ctx.arcTo(x + w, y, x + w, y + h, radius);
  ctx.arcTo(x + w, y + h, x, y + h, radius);
  ctx.arcTo(x, y + h, x, y, radius);
  ctx.arcTo(x, y, x + w, y, radius);
  ctx.closePath();
}

function drawCover(
  ctx: CanvasRenderingContext2D,
  img: HTMLImageElement | null,
  x: number,
  y: number,
  size: number,
  radius: number,
) {
  ctx.save();
  roundRect(ctx, x, y, size, size, radius);
  ctx.clip();
  if (img) {
    ctx.drawImage(img, x, y, size, size);
  } else {
    ctx.fillStyle = 'rgba(255,255,255,0.08)';
    ctx.fillRect(x, y, size, size);
  }
  ctx.restore();
  ctx.save();
  roundRect(ctx, x, y, size, size, radius);
  ctx.strokeStyle = 'rgba(255,255,255,0.16)';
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

function drawBackdrop(ctx: CanvasRenderingContext2D, w: number, h: number, hue: number) {
  const bg = ctx.createLinearGradient(0, 0, w, h);
  bg.addColorStop(0, '#0a0a0e');
  bg.addColorStop(0.55, '#121118');
  bg.addColorStop(1, '#08080b');
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, w, h);

  const glow1 = ctx.createRadialGradient(
    w * 0.18,
    h * 0.16,
    40,
    w * 0.18,
    h * 0.16,
    Math.max(w, h) * 0.62,
  );
  glow1.addColorStop(0, `hsla(${hue}, 92%, 55%, 0.34)`);
  glow1.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = glow1;
  ctx.fillRect(0, 0, w, h);

  const glow2 = ctx.createRadialGradient(
    w * 0.85,
    h * 0.82,
    40,
    w * 0.85,
    h * 0.82,
    Math.max(w, h) * 0.56,
  );
  glow2.addColorStop(0, `hsla(${(hue + 56) % 360}, 84%, 52%, 0.24)`);
  glow2.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = glow2;
  ctx.fillRect(0, 0, w, h);

  ctx.strokeStyle = 'rgba(255,255,255,0.04)';
  ctx.lineWidth = 1;
  const step = 90;
  for (let x = step; x < w; x += step) {
    ctx.beginPath();
    ctx.moveTo(x, 0);
    ctx.lineTo(x, h);
    ctx.stroke();
  }
  for (let y = step; y < h; y += step) {
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(w, y);
    ctx.stroke();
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
  roundRect(ctx, pad * 0.5, pad * 0.5, w - pad, h - pad, 36);
  ctx.strokeStyle = 'rgba(255,255,255,0.12)';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#ff5500';
  ctx.font = '700 26px system-ui, -apple-system, sans-serif';
  ctx.fillText(`SOUNDCLOUD DESKTOP · ${labels.yearLabel.toUpperCase()}`, pad, pad + 30);

  ctx.textAlign = 'right';
  ctx.fillStyle = 'rgba(255,255,255,0.68)';
  ctx.font = '600 24px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(data.archetype.dnaCode, w - pad, pad + 30);

  ctx.textAlign = 'left';
  ctx.fillStyle = 'rgba(255,255,255,0.44)';
  ctx.font = '500 22px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(labels.monograph.toUpperCase(), pad, h - pad - 4);

  ctx.textAlign = 'right';
  ctx.fillText(`sc-desktop // ${data.year}`, w - pad, h - pad - 4);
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

  const pad = Math.round(Math.min(w, h) * 0.075);
  const hue = data.archetype.accentHue || 20;
  drawBackdrop(ctx, w, h, hue);
  drawChrome(ctx, w, h, data, labels, pad);

  const isWide = aspect === 'wide16x9';
  const topY = pad + 92;
  const contentH = h - topY - pad - 56;
  const contentW = w - pad * 2;

  if (template === 'passport') {
    const [cover, avatar] = await Promise.all([
      loadImage(data.topTracks[0]?.artworkUrl),
      loadImage(data.topArtists[0]?.avatarUrl),
    ]);
    if (isCancelled?.()) return;

    ctx.fillStyle = '#ffffff';
    ctx.font = `800 ${isWide ? 82 : 92}px system-ui, -apple-system, sans-serif`;
    ctx.fillText(fitText(ctx, labels.archetypeTitle, contentW), pad, topY + 84);

    ctx.fillStyle = 'rgba(255,255,255,0.72)';
    ctx.font = '400 30px system-ui, -apple-system, sans-serif';
    ctx.fillText(fitText(ctx, labels.archetypeDesc, contentW), pad, topY + 136);

    const gridY = topY + 190;
    const stats: ReadonlyArray<[string, string]> = [
      [labels.minutes, data.totals.minutes.toLocaleString()],
      [labels.plays, data.totals.plays.toLocaleString()],
      [labels.tracks, data.totals.uniqueTracks.toLocaleString()],
      [labels.artists, data.totals.uniqueArtists.toLocaleString()],
    ];
    const cols = isWide ? 4 : 2;
    const cellW = (contentW - (cols - 1) * 24) / cols;
    const cellH = isWide ? 164 : 176;
    stats.forEach(([lbl, val], i) => {
      const col = i % cols;
      const row = Math.floor(i / cols);
      const x = pad + col * (cellW + 24);
      const y = gridY + row * (cellH + 24);
      roundRect(ctx, x, y, cellW, cellH, 24);
      ctx.fillStyle = 'rgba(255,255,255,0.06)';
      ctx.fill();
      ctx.strokeStyle = 'rgba(255,255,255,0.12)';
      ctx.lineWidth = 1.5;
      ctx.stroke();

      ctx.fillStyle = 'rgba(255,255,255,0.56)';
      ctx.font = '600 22px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.fillText(lbl.toUpperCase(), x + 28, y + 48);

      ctx.fillStyle = '#ffffff';
      ctx.font = '800 58px system-ui, -apple-system, sans-serif';
      ctx.fillText(val, x + 28, y + 126);
    });

    const cardY = gridY + (isWide ? cellH + 36 : cellH * 2 + 64);
    const cardH = Math.min(260, h - pad - 82 - cardY);
    const halfW = (contentW - 24) / 2;

    if (data.topArtists[0] && cardH > 120) {
      roundRect(ctx, pad, cardY, halfW, cardH, 26);
      ctx.fillStyle = 'rgba(255,255,255,0.06)';
      ctx.fill();
      drawCover(ctx, avatar, pad + 24, cardY + (cardH - 116) / 2, 116, 58);
      ctx.fillStyle = 'rgba(255,255,255,0.54)';
      ctx.font = '600 20px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.fillText(labels.topArtist.toUpperCase(), pad + 162, cardY + cardH / 2 - 18);
      ctx.fillStyle = '#ffffff';
      ctx.font = '700 34px system-ui, -apple-system, sans-serif';
      ctx.fillText(
        fitText(ctx, data.topArtists[0].name, halfW - 188),
        pad + 162,
        cardY + cardH / 2 + 20,
      );
      if (data.topArtists[0].topListenerPct != null) {
        ctx.fillStyle = '#ff6a1f';
        ctx.font = '700 22px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(
          labels.topPctLabel(data.topArtists[0].topListenerPct),
          pad + 162,
          cardY + cardH / 2 + 56,
        );
      }
    }

    if (data.topTracks[0] && cardH > 120) {
      const rx = pad + halfW + 24;
      roundRect(ctx, rx, cardY, halfW, cardH, 26);
      ctx.fillStyle = 'rgba(255,255,255,0.06)';
      ctx.fill();
      drawCover(ctx, cover, rx + 24, cardY + (cardH - 116) / 2, 116, 18);
      ctx.fillStyle = 'rgba(255,255,255,0.54)';
      ctx.font = '600 20px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.fillText(labels.topTrack.toUpperCase(), rx + 162, cardY + cardH / 2 - 18);
      ctx.fillStyle = '#ffffff';
      ctx.font = '700 32px system-ui, -apple-system, sans-serif';
      ctx.fillText(
        fitText(ctx, data.topTracks[0].title, halfW - 188),
        rx + 162,
        cardY + cardH / 2 + 20,
      );
      if (data.topTracks[0].topListenerPct != null) {
        ctx.fillStyle = '#ff6a1f';
        ctx.font = '700 22px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(
          labels.topPctLabel(data.topTracks[0].topListenerPct),
          rx + 162,
          cardY + cardH / 2 + 56,
        );
      }
    }
    return;
  }

  if (template === 'topFive') {
    const items = data.topTracks.slice(0, 5);
    const covers = await Promise.all(items.map((tr) => loadImage(tr.artworkUrl)));
    if (isCancelled?.()) return;

    ctx.fillStyle = '#ffffff';
    ctx.font = `800 ${isWide ? 68 : 78}px system-ui, -apple-system, sans-serif`;
    ctx.fillText(labels.topFiveTitle, pad, topY + 72);

    const listY = topY + 124;
    const rowGap = isWide ? 16 : 22;
    const rowH = Math.min(210, Math.floor((contentH - 124 - rowGap * 4) / 5));

    items.forEach((tr, idx) => {
      const y = listY + idx * (rowH + rowGap);
      roundRect(ctx, pad, y, contentW, rowH, 22);
      ctx.fillStyle = idx === 0 ? 'rgba(255,85,0,0.16)' : 'rgba(255,255,255,0.055)';
      ctx.fill();
      ctx.strokeStyle = idx === 0 ? 'rgba(255,85,0,0.42)' : 'rgba(255,255,255,0.1)';
      ctx.lineWidth = 1.5;
      ctx.stroke();

      ctx.fillStyle = idx === 0 ? '#ff6a1f' : 'rgba(255,255,255,0.45)';
      ctx.font = '800 36px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.fillText(`0${idx + 1}`, pad + 26, y + rowH / 2 + 13);

      const artSize = Math.min(rowH - 28, 128);
      drawCover(ctx, covers[idx] ?? null, pad + 96, y + (rowH - artSize) / 2, artSize, 14);

      const textX = pad + 118 + artSize;
      const textMaxW = contentW - (118 + artSize) - 180;
      ctx.fillStyle = '#ffffff';
      ctx.font = '700 34px system-ui, -apple-system, sans-serif';
      ctx.fillText(fitText(ctx, tr.title, textMaxW), textX, y + rowH / 2 - 4);

      ctx.fillStyle = 'rgba(255,255,255,0.62)';
      ctx.font = '500 25px system-ui, -apple-system, sans-serif';
      ctx.fillText(fitText(ctx, tr.artistName, textMaxW), textX, y + rowH / 2 + 32);

      ctx.textAlign = 'right';
      ctx.fillStyle = '#ffffff';
      ctx.font = '700 32px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.fillText(
        `${tr.plays}x`,
        pad + contentW - 28,
        y + rowH / 2 + (tr.topListenerPct != null ? -2 : 12),
      );
      if (tr.topListenerPct != null) {
        ctx.fillStyle = '#ff6a1f';
        ctx.font = '700 21px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(labels.topPctLabel(tr.topListenerPct), pad + contentW - 28, y + rowH / 2 + 28);
      }
      ctx.textAlign = 'left';
    });
    return;
  }

  if (template === 'sonicMap') {
    ctx.fillStyle = '#ffffff';
    ctx.font = `800 ${isWide ? 64 : 76}px system-ui, -apple-system, sans-serif`;
    ctx.fillText(labels.galaxyTitle, pad, topY + 68);

    ctx.fillStyle = 'rgba(255,255,255,0.68)';
    ctx.font = '600 26px ui-monospace, SFMono-Regular, Menlo, monospace';
    ctx.fillText(labels.diversity, pad, topY + 112);

    const cx = w * 0.5;
    const cy = topY + 140 + (contentH - 220) * 0.5;
    const radius = Math.min(contentW * 0.44, (contentH - 240) * 0.46);

    ctx.strokeStyle = 'rgba(255,255,255,0.12)';
    ctx.lineWidth = 2;
    for (const m of [0.35, 0.68, 1]) {
      ctx.beginPath();
      ctx.arc(cx, cy, radius * m, 0, Math.PI * 2);
      ctx.stroke();
    }

    const clusterColors = new Map<number, string>();
    for (const c of data.sonic.clusters) {
      clusterColors.set(c.id, c.colorHex || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500');
    }

    const maxPlays = Math.max(1, ...data.sonic.galaxy.map((p) => p.plays));
    for (const pt of data.sonic.galaxy) {
      const px = cx + pt.x * radius;
      const py = cy - pt.y * radius;
      const color =
        clusterColors.get(pt.clusterId) ??
        CLUSTER_HEX[pt.clusterId % CLUSTER_HEX.length] ??
        '#ff5500';
      const r = 8 + Math.sqrt(pt.plays / maxPlays) * 20;
      const g = ctx.createRadialGradient(px, py, 2, px, py, r * 2.4);
      g.addColorStop(0, `${color}70`);
      g.addColorStop(1, `${color}00`);
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.arc(px, py, r * 2.4, 0, Math.PI * 2);
      ctx.fill();

      ctx.beginPath();
      ctx.arc(px, py, r, 0, Math.PI * 2);
      ctx.fillStyle = color;
      ctx.fill();
    }

    const legendY = h - pad - 98;
    let lx = pad;
    ctx.font = '600 24px system-ui, -apple-system, sans-serif';
    for (const c of data.sonic.clusters.slice(0, 4)) {
      const col = clusterColors.get(c.id) || CLUSTER_HEX[c.id % CLUSTER_HEX.length] || '#ff5500';
      const label = `${c.topGenre || `C${c.id + 1}`} ${c.sharePct}%`;
      const itemW = 28 + ctx.measureText(label).width;
      if (lx + itemW > w - pad) break;
      ctx.fillStyle = col;
      ctx.beginPath();
      ctx.arc(lx + 10, legendY - 8, 10, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = '#ffffff';
      ctx.fillText(label, lx + 28, legendY);
      lx += itemW + 30;
    }
    return;
  }

  if (template === 'eraStrip') {
    ctx.fillStyle = '#ffffff';
    ctx.font = `800 ${isWide ? 64 : 74}px system-ui, -apple-system, sans-serif`;
    ctx.fillText(labels.erasTitle, pad, topY + 68);

    const cols = isWide ? 4 : 3;
    const rows = Math.ceil(12 / cols);
    const gap = 18;
    const gridY = topY + 112;
    const tileW = (contentW - gap * (cols - 1)) / cols;
    const tileH = Math.min(260, (contentH - 120 - gap * (rows - 1)) / rows);
    const byMonth = new Map(data.eras.map((e) => [e.month, e]));

    for (let m = 1; m <= 12; m += 1) {
      const idx = m - 1;
      const col = idx % cols;
      const row = Math.floor(idx / cols);
      const x = pad + col * (tileW + gap);
      const y = gridY + row * (tileH + gap);
      const era = byMonth.get(m);

      roundRect(ctx, x, y, tileW, tileH, 20);
      ctx.fillStyle = era ? 'rgba(255,255,255,0.07)' : 'rgba(255,255,255,0.025)';
      ctx.fill();
      ctx.strokeStyle = data.sonic.pivotMonth?.month === m ? '#ff5500' : 'rgba(255,255,255,0.12)';
      ctx.lineWidth = data.sonic.pivotMonth?.month === m ? 3 : 1.5;
      ctx.stroke();

      ctx.fillStyle = '#ff6a1f';
      ctx.font = '700 22px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.fillText((labels.months[idx] ?? String(m)).toUpperCase(), x + 20, y + 38);

      if (era) {
        ctx.fillStyle = '#ffffff';
        ctx.font = '700 28px system-ui, -apple-system, sans-serif';
        ctx.fillText(
          fitText(ctx, era.topArtistName || era.topGenre || '-', tileW - 40),
          x + 20,
          y + Math.min(tileH - 54, 92),
        );
        ctx.fillStyle = 'rgba(255,255,255,0.6)';
        ctx.font = '500 21px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(`${era.minutes}m · ${era.plays}x`, x + 20, y + tileH - 22);
      }
    }
    return;
  }

  const twin = data.soundTwin;
  const twinRevealed = Boolean(twin?.isRevealed && twin.name);
  const twinImg = twinRevealed ? await loadImage(twin?.avatarUrl) : null;
  if (isCancelled?.()) return;
  ctx.fillStyle = '#ffffff';
  ctx.font = `800 ${isWide ? 68 : 78}px system-ui, -apple-system, sans-serif`;
  ctx.fillText(labels.soundTwin, pad, topY + 72);

  const boxY = topY + 130;
  const avatarSize = isWide ? 240 : 280;
  if (twinRevealed && twinImg) {
    drawCover(ctx, twinImg, pad, boxY, avatarSize, avatarSize / 2);
  } else {
    const cx = pad + avatarSize / 2;
    const cy = boxY + avatarSize / 2;
    const orb = ctx.createRadialGradient(
      cx - avatarSize * 0.18,
      cy - avatarSize * 0.18,
      avatarSize * 0.08,
      cx,
      cy,
      avatarSize * 0.54,
    );
    orb.addColorStop(0, '#ff8533');
    orb.addColorStop(0.55, '#8b5cf6');
    orb.addColorStop(1, '#151522');
    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, avatarSize / 2, 0, Math.PI * 2);
    ctx.fillStyle = orb;
    ctx.fill();
    ctx.strokeStyle = 'rgba(255,255,255,0.22)';
    ctx.lineWidth = 3;
    ctx.stroke();
    ctx.restore();
  }

  const infoX = pad + avatarSize + 44;
  ctx.fillStyle = '#ff6a1f';
  ctx.font = '800 54px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(
    twin ? `${twin.similarityPct}%` : `${data.sonic.diversityScore}/100`,
    infoX,
    boxY + 86,
  );
  ctx.fillStyle = '#ffffff';
  ctx.font = '800 52px system-ui, -apple-system, sans-serif';
  ctx.fillText(
    fitText(
      ctx,
      twinRevealed && twin ? twin.name : labels.twinAnonName,
      contentW - avatarSize - 44,
    ),
    infoX,
    boxY + 158,
  );
  ctx.fillStyle = 'rgba(255,255,255,0.68)';
  ctx.font = '500 26px system-ui, -apple-system, sans-serif';
  ctx.fillText(fitText(ctx, labels.matchPct, contentW - avatarSize - 44), infoX, boxY + 206);

  if (labels.twinClues.length > 0) {
    ctx.fillStyle = 'rgba(255,255,255,0.78)';
    ctx.font = '600 24px ui-monospace, SFMono-Regular, Menlo, monospace';
    ctx.fillText(
      fitText(ctx, labels.twinClues.join(' · '), contentW - avatarSize - 44),
      infoX,
      boxY + 252,
    );
  }

  const giftTracks = (twin?.sharedTracks.length ? twin.sharedTracks : twin?.giftTracks) ?? [];
  let ty = boxY + avatarSize + 64;
  for (const tr of giftTracks.slice(0, 3)) {
    if (ty + 96 > h - pad - 60) break;
    roundRect(ctx, pad, ty, contentW, 88, 18);
    ctx.fillStyle = 'rgba(255,255,255,0.06)';
    ctx.fill();
    ctx.fillStyle = '#ffffff';
    ctx.font = '700 28px system-ui, -apple-system, sans-serif';
    ctx.fillText(fitText(ctx, `${tr.artistName} - ${tr.title}`, contentW - 48), pad + 26, ty + 54);
    ty += 108;
  }
}
