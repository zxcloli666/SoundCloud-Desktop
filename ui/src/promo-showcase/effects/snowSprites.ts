export type SnowSprites = {
  crystal: HTMLCanvasElement | null;
  soft: HTMLCanvasElement | null;
  bokeh: HTMLCanvasElement | null;
};

export function hexToRgb(
  hex: string | undefined,
  fallback: [number, number, number],
): [number, number, number] {
  if (!hex || !/^#[0-9a-f]{6}$/i.test(hex)) return fallback;
  return [
    Number.parseInt(hex.slice(1, 3), 16),
    Number.parseInt(hex.slice(3, 5), 16),
    Number.parseInt(hex.slice(5, 7), 16),
  ];
}

function makeCanvas(size: number): HTMLCanvasElement | null {
  if (typeof document === 'undefined' || typeof document.createElement !== 'function') return null;
  const el = document.createElement('canvas');
  el.width = size;
  el.height = size;
  return el;
}

export function buildSnowSprites(rgb: [number, number, number], isLight: boolean): SnowSprites {
  const [r, g, b] = rgb;
  const crystal = makeCanvas(44);
  if (crystal) {
    const ctx = crystal.getContext('2d');
    if (ctx) {
      ctx.translate(22, 22);
      const glow = ctx.createRadialGradient(0, 0, 0, 0, 0, 18);
      glow.addColorStop(0, `rgba(${r},${g},${b},${isLight ? 0.52 : 0.72})`);
      glow.addColorStop(0.45, `rgba(${r},${g},${b},${isLight ? 0.16 : 0.24})`);
      glow.addColorStop(1, `rgba(${r},${g},${b},0)`);
      ctx.fillStyle = glow;
      ctx.beginPath();
      ctx.arc(0, 0, 18, 0, Math.PI * 2);
      ctx.fill();

      ctx.strokeStyle = `rgba(${r},${g},${b},0.94)`;
      ctx.lineWidth = 1.45;
      ctx.lineCap = 'round';
      for (let i = 0; i < 6; i++) {
        ctx.save();
        ctx.rotate((Math.PI / 3) * i);
        ctx.beginPath();
        ctx.moveTo(0, 0);
        ctx.lineTo(0, -14.5);
        ctx.moveTo(0, -6.5);
        ctx.lineTo(-3.4, -9.8);
        ctx.moveTo(0, -6.5);
        ctx.lineTo(3.4, -9.8);
        ctx.moveTo(0, -10.8);
        ctx.lineTo(-2.5, -13.1);
        ctx.moveTo(0, -10.8);
        ctx.lineTo(2.5, -13.1);
        ctx.stroke();
        ctx.restore();
      }
    }
  }

  const soft = makeCanvas(32);
  if (soft) {
    const ctx = soft.getContext('2d');
    if (ctx) {
      const grad = ctx.createRadialGradient(16, 16, 1, 16, 16, 15);
      grad.addColorStop(0, `rgba(${r},${g},${b},0.98)`);
      grad.addColorStop(0.38, `rgba(${r},${g},${b},0.65)`);
      grad.addColorStop(0.72, `rgba(${r},${g},${b},0.18)`);
      grad.addColorStop(1, `rgba(${r},${g},${b},0)`);
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, 32, 32);
    }
  }

  const bokeh = makeCanvas(48);
  if (bokeh) {
    const ctx = bokeh.getContext('2d');
    if (ctx) {
      const grad = ctx.createRadialGradient(24, 24, 2, 24, 24, 23);
      grad.addColorStop(0, `rgba(${r},${g},${b},0.42)`);
      grad.addColorStop(0.52, `rgba(${r},${g},${b},0.22)`);
      grad.addColorStop(0.84, `rgba(${r},${g},${b},0.06)`);
      grad.addColorStop(1, `rgba(${r},${g},${b},0)`);
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, 48, 48);
    }
  }

  return { crystal, soft, bokeh };
}
