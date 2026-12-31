export type QuoteCardStyle = 'aurora' | 'obsidian' | 'editorial' | 'vinyl';

export type QuoteCardInput = {
  lines: ReadonlyArray<string>;
  title: string;
  artist: string;
  coverSrc: string | null;
  style: QuoteCardStyle;
  accent: string;
};

function wrapLines(ctx: CanvasRenderingContext2D, text: string, maxW: number): string[] {
  const words = text.split(/\s+/);
  const out: string[] = [];
  let current = '';
  for (const word of words) {
    const candidate = current ? `${current} ${word}` : word;
    if (ctx.measureText(candidate).width <= maxW) {
      current = candidate;
    } else {
      if (current) out.push(current);
      current = word;
    }
  }
  if (current) out.push(current);
  return out.length > 0 ? out : [text];
}

function roundRectPath(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.lineTo(x + w - r, y);
  ctx.quadraticCurveTo(x + w, y, x + w, y + r);
  ctx.lineTo(x + w, y + h - r);
  ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
  ctx.lineTo(x + r, y + h);
  ctx.quadraticCurveTo(x, y + h, x, y + h - r);
  ctx.lineTo(x, y + r);
  ctx.quadraticCurveTo(x, y, x + r, y);
  ctx.closePath();
}

function loadImage(src: string): Promise<HTMLImageElement | null> {
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => resolve(img);
    img.onerror = () => resolve(null);
    img.src = src;
  });
}

export async function renderQuoteCard(
  canvas: HTMLCanvasElement,
  input: QuoteCardInput,
): Promise<void> {
  const W = 1080;
  const H = 1280;
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const accent = input.accent || '#ff5500';
  const isLight = input.style === 'editorial';

  const bg = ctx.createLinearGradient(0, 0, W, H);
  if (input.style === 'aurora') {
    bg.addColorStop(0, '#141126');
    bg.addColorStop(0.55, '#1d1432');
    bg.addColorStop(1, '#090910');
  } else if (input.style === 'editorial') {
    bg.addColorStop(0, '#f7f4ee');
    bg.addColorStop(1, '#ebe4d8');
  } else if (input.style === 'vinyl') {
    bg.addColorStop(0, '#181414');
    bg.addColorStop(1, '#0b0a0c');
  } else {
    bg.addColorStop(0, '#0d0e12');
    bg.addColorStop(1, '#16171f');
  }
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, W, H);

  const glow = ctx.createRadialGradient(W * 0.82, H * 0.16, 20, W * 0.82, H * 0.16, W * 0.72);
  glow.addColorStop(0, isLight ? `${accent}26` : `${accent}55`);
  glow.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = glow;
  ctx.fillRect(0, 0, W, H);

  const glow2 = ctx.createRadialGradient(W * 0.15, H * 0.85, 20, W * 0.15, H * 0.85, W * 0.65);
  glow2.addColorStop(0, isLight ? `${accent}18` : 'rgba(104, 130, 255, 0.22)');
  glow2.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = glow2;
  ctx.fillRect(0, 0, W, H);

  const pad = 84;
  roundRectPath(ctx, 44, 44, W - 88, H - 88, 42);
  ctx.strokeStyle = isLight ? 'rgba(20, 20, 24, 0.12)' : 'rgba(255, 255, 255, 0.12)';
  ctx.lineWidth = 2;
  ctx.stroke();

  const coverImg = input.coverSrc ? await loadImage(input.coverSrc) : null;
  const artSize = 148;
  const artX = pad;
  const artY = pad + 12;

  ctx.save();
  roundRectPath(ctx, artX, artY, artSize, artSize, input.style === 'vinyl' ? artSize / 2 : 24);
  ctx.clip();
  if (coverImg) {
    ctx.drawImage(coverImg, artX, artY, artSize, artSize);
  } else {
    ctx.fillStyle = accent;
    ctx.fillRect(artX, artY, artSize, artSize);
  }
  ctx.restore();

  const metaX = artX + artSize + 34;
  ctx.fillStyle = isLight ? '#18181b' : '#ffffff';
  ctx.font = '700 36px Inter, system-ui, sans-serif';
  ctx.fillText(input.title.slice(0, 34), metaX, artY + 64);

  ctx.fillStyle = isLight ? 'rgba(24, 24, 27, 0.62)' : 'rgba(255, 255, 255, 0.64)';
  ctx.font = '500 28px Inter, system-ui, sans-serif';
  ctx.fillText(input.artist.slice(0, 38), metaX, artY + 108);

  const maxTextW = W - pad * 2;
  const fontSize = input.lines.length >= 4 ? 46 : input.lines.length === 3 ? 52 : 58;
  const lineH = Math.round(fontSize * 1.32);
  ctx.font = `750 ${fontSize}px Inter, system-ui, sans-serif`;

  const renderedLines: string[] = [];
  for (const line of input.lines) {
    const wrapped = wrapLines(ctx, line.trim(), maxTextW);
    for (const part of wrapped) renderedLines.push(part);
  }

  const blockH = renderedLines.length * lineH;
  const areaTop = artY + artSize + 90;
  const areaBottom = H - pad - 110;
  let y = Math.max(areaTop + fontSize, (areaTop + areaBottom - blockH) / 2 + fontSize);

  ctx.fillStyle = accent;
  ctx.fillRect(pad, y - fontSize - 30, 56, 6);

  ctx.fillStyle = isLight ? '#151518' : '#ffffff';
  for (const line of renderedLines.slice(0, 10)) {
    ctx.fillText(line, pad, y);
    y += lineH;
  }

  ctx.fillStyle = isLight ? 'rgba(24, 24, 27, 0.42)' : 'rgba(255, 255, 255, 0.42)';
  ctx.font = '600 24px Inter, system-ui, sans-serif';
  ctx.fillText('SoundCloud Desktop', pad, H - pad);
}
