export function drawTrapNation(
  ctx: CanvasRenderingContext2D,
  cssW: number,
  cssH: number,
  bins: Float32Array,
  accent: readonly [number, number, number],
  glowEnabled: boolean,
) {
  const n = bins.length;
  if (n === 0 || cssW <= 0 || cssH <= 0) return;

  let bass = 0;
  const bassCount = Math.min(8, n);
  for (let i = 0; i < bassCount; i += 1) bass += bins[i] ?? 0;
  bass /= Math.max(1, bassCount);

  const cx = cssW * 0.5;
  const cy = cssH * 0.5;
  const minDim = Math.min(cssW, cssH);
  const baseRadius = minDim * 0.19 + bass * minDim * 0.045;
  const maxSpike = minDim * 0.24;

  const [ar, ag, ab] = accent;

  if (glowEnabled && bass > 0.04) {
    const halo = ctx.createRadialGradient(
      cx,
      cy,
      baseRadius * 0.8,
      cx,
      cy,
      baseRadius + maxSpike * 1.15,
    );
    halo.addColorStop(
      0,
      `rgba(${ar}, ${ag}, ${ab}, ${(0.24 * Math.min(1, bass * 1.6)).toFixed(3)})`,
    );
    halo.addColorStop(
      0.55,
      `rgba(${ar}, ${ag}, ${ab}, ${(0.08 * Math.min(1, bass * 1.4)).toFixed(3)})`,
    );
    halo.addColorStop(1, 'rgba(0, 0, 0, 0)');
    ctx.fillStyle = halo;
    ctx.beginPath();
    ctx.arc(cx, cy, baseRadius + maxSpike * 1.15, 0, Math.PI * 2);
    ctx.fill();
  }

  const drawLayer = (
    scale: number,
    color: string,
    fillAlpha: number,
    lineW: number,
    offsetRad: number,
  ) => {
    const points = n * 2;
    ctx.beginPath();
    for (let i = 0; i <= points; i += 1) {
      const idx = i % points;
      const mirrorIdx = idx < n ? idx : points - 1 - idx;
      const energy = Math.min(1, bins[mirrorIdx] ?? 0) ** 1.15;
      const r = baseRadius + energy * maxSpike * scale;
      const angle = (idx / points) * Math.PI * 2 - Math.PI * 0.5 + offsetRad;
      const x = cx + Math.cos(angle) * r;
      const y = cy + Math.sin(angle) * r;
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.closePath();
    if (fillAlpha > 0) {
      ctx.fillStyle = color.replace('ALPHA', fillAlpha.toFixed(3));
      ctx.fill();
    }
    ctx.lineWidth = lineW;
    ctx.strokeStyle = color.replace('ALPHA', '0.88');
    ctx.stroke();
  };

  drawLayer(1.16, `rgba(${ar}, ${ag}, ${ab}, ALPHA)`, 0.16, 2.2, 0.018);
  drawLayer(0.95, 'rgba(255, 255, 255, ALPHA)', 0.1, 1.8, 0);

  ctx.beginPath();
  ctx.arc(cx, cy, baseRadius, 0, Math.PI * 2);
  ctx.fillStyle = 'rgba(10, 10, 14, 0.62)';
  ctx.fill();
  ctx.lineWidth = 2.2;
  ctx.strokeStyle = `rgba(${ar}, ${ag}, ${ab}, 0.85)`;
  ctx.stroke();
}
