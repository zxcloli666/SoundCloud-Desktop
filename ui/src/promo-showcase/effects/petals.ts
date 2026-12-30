import type { PointerField, PromoEffectConfig } from '../types';
import type { EffectFactory, EffectRuntime, EffectScene } from './types';

type Petal = {
  x: number;
  y: number;
  vx: number;
  vy: number;
  size: number;
  rot: number;
  spin: number;
  phase: number;
  alpha: number;
  color: string;
};

const COLORS = ['#fbcfe8', '#f9a8d4', '#f472b6', '#fde2f3', '#fda4af'];

function spawnPetal(
  width: number,
  height: number,
  speed: number,
  wind: number,
  tint?: string,
  scatter = false,
): Petal {
  return {
    x: Math.random() * (width + 40) - 20,
    y: scatter ? Math.random() * height : -18 - Math.random() * 32,
    vx: (wind * 26 + 10 + Math.random() * 14) * speed,
    vy: (18 + Math.random() * 24) * speed,
    size: 4.5 + Math.random() * 4.5,
    rot: Math.random() * Math.PI * 2,
    spin: (Math.random() - 0.5) * 1.6,
    phase: Math.random() * Math.PI * 2,
    alpha: 0.45 + Math.random() * 0.42,
    color: tint ?? COLORS[Math.floor(Math.random() * COLORS.length)] ?? '#f9a8d4',
  };
}

export const createPetalsScene: EffectFactory = (
  config: PromoEffectConfig,
  runtime: EffectRuntime,
): EffectScene => {
  let width = Math.max(1, runtime.width);
  let height = Math.max(1, runtime.height);
  const density = Math.max(0.2, Math.min(2.5, config.density ?? 1));
  const speed = Math.max(0.2, Math.min(2.5, config.speed ?? 1));
  const wind = Math.max(-2.5, Math.min(2.5, config.wind ?? 0.35));
  const count = Math.max(
    24,
    Math.min(80, Math.round(((width * height) / 4200) * density * runtime.quality)),
  );
  const petals: Petal[] = Array.from({ length: count }, () =>
    spawnPetal(width, height, speed, wind, config.tint, true),
  );

  return {
    resize(nextW, nextH) {
      width = Math.max(1, nextW);
      height = Math.max(1, nextH);
    },
    step(dt, elapsed, pointer: PointerField) {
      for (const p of petals) {
        if (pointer.inside) {
          const dx = p.x - pointer.x;
          const dy = p.y - pointer.y;
          const d2 = dx * dx + dy * dy;
          if (d2 < 14_400 && d2 > 1) {
            const d = Math.sqrt(d2);
            const f = (1 - d / 120) * 95;
            p.x += ((dx / d) * f + pointer.vx * 0.12) * dt;
            p.y += (dy / d) * f * 0.5 * dt;
          }
        }
        p.x += (p.vx + Math.sin(elapsed * 1.4 + p.phase) * 18) * dt;
        p.y += (p.vy + Math.cos(elapsed * 1.1 + p.phase) * 6) * dt;
        p.rot += p.spin * dt;
        if (p.y > height + 24 || p.x > width + 36) {
          Object.assign(p, spawnPetal(width, height, speed, wind, config.tint, false));
          p.x = Math.random() * width - 24;
        }
      }
    },
    draw(ctx) {
      for (const p of petals) {
        ctx.save();
        ctx.translate(p.x, p.y);
        ctx.rotate(p.rot);
        ctx.globalAlpha = p.alpha;
        ctx.fillStyle = p.color;
        ctx.beginPath();
        ctx.moveTo(0, -p.size);
        ctx.bezierCurveTo(p.size * 0.85, -p.size * 0.55, p.size * 0.75, p.size * 0.65, 0, p.size);
        ctx.bezierCurveTo(
          -p.size * 0.75,
          p.size * 0.65,
          -p.size * 0.85,
          -p.size * 0.55,
          0,
          -p.size,
        );
        ctx.fill();
        ctx.restore();
      }
      ctx.globalAlpha = 1;
    },
  };
};
