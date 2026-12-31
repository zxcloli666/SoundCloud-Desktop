import type { PointerField, PromoEffectConfig } from '../types';
import type { EffectFactory, EffectRuntime, EffectScene } from './types';

type Star = {
  x: number;
  y: number;
  size: number;
  depth: number;
  phase: number;
  freq: number;
  glint: boolean;
  color: string;
};

const DARK_COLORS = ['#ffffff', '#e0f2fe', '#fef08a', '#ddd6fe'];
const LIGHT_COLORS = ['#4f46e5', '#0284c7', '#d97706', '#7c3aed'];

export const createStarsScene: EffectFactory = (
  config: PromoEffectConfig,
  runtime: EffectRuntime,
): EffectScene => {
  let width = Math.max(1, runtime.width);
  let height = Math.max(1, runtime.height);
  const density = Math.max(0.2, Math.min(2.5, config.density ?? 1));
  const speed = Math.max(0.2, Math.min(2.5, config.speed ?? 1));
  const palette = runtime.isLight ? LIGHT_COLORS : DARK_COLORS;
  const count = Math.max(
    36,
    Math.min(120, Math.round(((width * height) / 3100) * density * runtime.quality)),
  );

  const stars: Star[] = Array.from({ length: count }, () => ({
    x: Math.random() * width,
    y: Math.random() * height,
    size: 0.9 + Math.random() * 2.1,
    depth: 0.3 + Math.random() * 0.9,
    phase: Math.random() * Math.PI * 2,
    freq: (1.2 + Math.random() * 2.4) * speed,
    glint: Math.random() < 0.24,
    color: config.tint ?? palette[Math.floor(Math.random() * palette.length)] ?? '#ffffff',
  }));

  let time = 0;
  let px = 0;
  let py = 0;

  return {
    resize(nextW, nextH) {
      const sx = nextW / width;
      const sy = nextH / height;
      width = Math.max(1, nextW);
      height = Math.max(1, nextH);
      for (const s of stars) {
        s.x *= sx;
        s.y *= sy;
      }
    },
    step(dt, elapsed, pointer: PointerField) {
      time = elapsed;
      const tx = pointer.inside ? pointer.nx * 14 : 0;
      const ty = pointer.inside ? pointer.ny * 10 : 0;
      const k = 1 - Math.exp(-5 * dt);
      px += (tx - px) * k;
      py += (ty - py) * k;
    },
    draw(ctx) {
      for (const s of stars) {
        const twinkle = 0.28 + 0.72 * (0.5 + 0.5 * Math.sin(time * s.freq + s.phase));
        const x = s.x - px * s.depth;
        const y = s.y - py * s.depth;
        ctx.globalAlpha = twinkle * (runtime.isLight ? 0.55 : 0.85);
        ctx.fillStyle = s.color;
        if (s.glint) {
          const r = s.size * 2.6;
          ctx.beginPath();
          ctx.moveTo(x, y - r);
          ctx.quadraticCurveTo(x, y, x + r, y);
          ctx.quadraticCurveTo(x, y, x, y + r);
          ctx.quadraticCurveTo(x, y, x - r, y);
          ctx.quadraticCurveTo(x, y, x, y - r);
          ctx.fill();
        } else {
          ctx.beginPath();
          ctx.arc(x, y, s.size, 0, Math.PI * 2);
          ctx.fill();
        }
      }
      ctx.globalAlpha = 1;
    },
  };
};
