import type { PointerField, PromoEffectConfig } from '../types';
import type { EffectFactory, EffectRuntime, EffectScene } from './types';

type Ribbon = {
  x: number;
  y: number;
  vx: number;
  vy: number;
  w: number;
  h: number;
  rot: number;
  spin: number;
  tilt: number;
  tiltSpeed: number;
  color: string;
};

const PALETTE = ['#fde047', '#fb7185', '#38bdf8', '#a78bfa', '#34d399', '#fb923c'];

function spawnRibbon(
  width: number,
  height: number,
  speed: number,
  wind: number,
  tint?: string,
  scatter = false,
): Ribbon {
  return {
    x: Math.random() * width,
    y: scatter ? Math.random() * height : -18 - Math.random() * 40,
    vx: (wind * 20 + (Math.random() - 0.5) * 32) * speed,
    vy: (28 + Math.random() * 42) * speed,
    w: 4.5 + Math.random() * 4.5,
    h: 2.6 + Math.random() * 2.8,
    rot: Math.random() * Math.PI * 2,
    spin: (Math.random() - 0.5) * 4.2,
    tilt: Math.random() * Math.PI * 2,
    tiltSpeed: 3 + Math.random() * 4,
    color: tint ?? PALETTE[Math.floor(Math.random() * PALETTE.length)] ?? '#fde047',
  };
}

export const createConfettiScene: EffectFactory = (
  config: PromoEffectConfig,
  runtime: EffectRuntime,
): EffectScene => {
  let width = Math.max(1, runtime.width);
  let height = Math.max(1, runtime.height);
  const density = Math.max(0.2, Math.min(2.5, config.density ?? 1));
  const speed = Math.max(0.2, Math.min(2.5, config.speed ?? 1));
  const wind = Math.max(-2.5, Math.min(2.5, config.wind ?? 0.2));
  const count = Math.max(
    28,
    Math.min(95, Math.round(((width * height) / 3600) * density * runtime.quality)),
  );
  const ribbons: Ribbon[] = Array.from({ length: count }, () =>
    spawnRibbon(width, height, speed, wind, config.tint, true),
  );

  return {
    resize(nextW, nextH) {
      width = Math.max(1, nextW);
      height = Math.max(1, nextH);
    },
    step(dt, elapsed, pointer: PointerField) {
      for (const r of ribbons) {
        if (pointer.inside) {
          const dx = r.x - pointer.x;
          const dy = r.y - pointer.y;
          const d2 = dx * dx + dy * dy;
          if (d2 < 14_400 && d2 > 1) {
            const d = Math.sqrt(d2);
            const f = (1 - d / 120) * 180;
            r.vx += ((dx / d) * f + pointer.vx * 0.14) * dt;
            r.spin += (dx > 0 ? 1 : -1) * 4 * dt;
          }
        }
        r.vx *= Math.exp(-1.2 * dt);
        r.x += (r.vx + Math.sin(elapsed * 2 + r.tilt) * 18) * dt;
        r.y += r.vy * dt;
        r.rot += r.spin * dt;
        r.tilt += r.tiltSpeed * dt;
        if (r.y > height + 20) {
          Object.assign(r, spawnRibbon(width, height, speed, wind, config.tint, false));
        } else if (r.x < -20) {
          r.x = width + 16;
        } else if (r.x > width + 20) {
          r.x = -16;
        }
      }
    },
    draw(ctx) {
      for (const r of ribbons) {
        const scaleY = Math.max(0.22, Math.abs(Math.cos(r.tilt)));
        ctx.save();
        ctx.translate(r.x, r.y);
        ctx.rotate(r.rot);
        ctx.scale(1, scaleY);
        ctx.globalAlpha = 0.78;
        ctx.fillStyle = r.color;
        ctx.fillRect(-r.w * 0.5, -r.h * 0.5, r.w, r.h);
        ctx.restore();
      }
      ctx.globalAlpha = 1;
    },
  };
};
