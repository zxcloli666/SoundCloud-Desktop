import type { PointerField, PromoEffectConfig } from '../types';
import type { EffectFactory, EffectRuntime, EffectScene } from './types';

type Spark = {
  x: number;
  y: number;
  vx: number;
  vy: number;
  size: number;
  life: number;
  maxLife: number;
  phase: number;
  color: string;
};

const COLORS = ['#fde047', '#fbbf24', '#fb923c', '#ff7a2f', '#fff3c4'];

function spawnSpark(
  width: number,
  height: number,
  speed: number,
  wind: number,
  tint?: string,
  scatter = false,
): Spark {
  const maxLife = 2.2 + Math.random() * 2.8;
  return {
    x: Math.random() * width,
    y: scatter ? Math.random() * height : height + 8 + Math.random() * 24,
    vx: (wind * 18 + (Math.random() - 0.5) * 26) * speed,
    vy: -(24 + Math.random() * 44) * speed,
    size: 1.2 + Math.random() * 2.2,
    life: scatter ? Math.random() * maxLife : 0,
    maxLife,
    phase: Math.random() * Math.PI * 2,
    color: tint ?? COLORS[Math.floor(Math.random() * COLORS.length)] ?? '#fbbf24',
  };
}

export const createSparksScene: EffectFactory = (
  config: PromoEffectConfig,
  runtime: EffectRuntime,
): EffectScene => {
  let width = Math.max(1, runtime.width);
  let height = Math.max(1, runtime.height);
  const density = Math.max(0.2, Math.min(2.5, config.density ?? 1));
  const speed = Math.max(0.2, Math.min(2.5, config.speed ?? 1));
  const wind = Math.max(-2.5, Math.min(2.5, config.wind ?? 0.2));
  const count = Math.max(
    30,
    Math.min(110, Math.round(((width * height) / 3400) * density * runtime.quality)),
  );
  const sparks: Spark[] = Array.from({ length: count }, () =>
    spawnSpark(width, height, speed, wind, config.tint, true),
  );

  return {
    resize(nextW, nextH) {
      width = Math.max(1, nextW);
      height = Math.max(1, nextH);
    },
    step(dt, elapsed, pointer: PointerField) {
      for (const s of sparks) {
        s.life += dt;
        if (pointer.inside) {
          const dx = s.x - pointer.x;
          const dy = s.y - pointer.y;
          const d2 = dx * dx + dy * dy;
          if (d2 < 14_400 && d2 > 1) {
            const d = Math.sqrt(d2);
            const f = (1 - d / 120) * 140;
            s.vx += ((dx / d) * f + pointer.vx * 0.16) * dt;
            s.vy += ((dy / d) * f * 0.6 - 30) * dt;
          }
        }
        s.x += (s.vx + Math.sin(elapsed * 2.4 + s.phase) * 14) * dt;
        s.y += s.vy * dt;
        if (s.life >= s.maxLife || s.y < -16) {
          Object.assign(s, spawnSpark(width, height, speed, wind, config.tint, false));
        }
      }
    },
    draw(ctx) {
      for (const s of sparks) {
        const t = s.life / s.maxLife;
        const flicker = 0.72 + 0.28 * Math.sin(s.life * 16 + s.phase);
        const alpha = Math.sin(Math.min(1, t) * Math.PI) * flicker * 0.9;
        ctx.globalAlpha = Math.max(0, alpha);
        ctx.strokeStyle = s.color;
        ctx.lineWidth = s.size;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(s.x, s.y);
        ctx.lineTo(s.x - s.vx * 0.055, s.y - s.vy * 0.055);
        ctx.stroke();
      }
      ctx.globalAlpha = 1;
    },
  };
};
