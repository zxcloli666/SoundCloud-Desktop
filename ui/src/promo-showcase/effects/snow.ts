import type { PointerField, PromoEffectConfig } from '../types';
import { buildSnowSprites, hexToRgb } from './snowSprites';
import type { EffectFactory, EffectRuntime, EffectScene } from './types';

type SnowLayer = 0 | 1 | 2;

type Snowflake = {
  layer: SnowLayer;
  x: number;
  y: number;
  radius: number;
  vy: number;
  vx: number;
  driftX: number;
  driftY: number;
  swayAmp: number;
  swayFreq: number;
  swayPhase: number;
  swayHarmonic: number;
  angle: number;
  spin: number;
  alpha: number;
  crystal: boolean;
};

function spawnFlake(
  layer: SnowLayer,
  width: number,
  height: number,
  speedScale: number,
  wind: number,
  scatterY: boolean,
): Snowflake {
  const rand = Math.random;
  const x = rand() * (width + 60) - 30;
  const y = scatterY ? rand() * (height + 40) - 20 : -14 - rand() * 34;

  if (layer === 0) {
    return {
      layer,
      x,
      y,
      radius: 0.9 + rand() * 1.15,
      vy: (13 + rand() * 14) * speedScale,
      vx: (wind * 10 + (rand() - 0.5) * 6) * speedScale,
      driftX: 0,
      driftY: 0,
      swayAmp: 6 + rand() * 9,
      swayFreq: 0.45 + rand() * 0.45,
      swayPhase: rand() * Math.PI * 2,
      swayHarmonic: 0.4 + rand() * 0.5,
      angle: 0,
      spin: 0,
      alpha: 0.24 + rand() * 0.3,
      crystal: false,
    };
  }
  if (layer === 1) {
    const isCrystal = rand() < 0.42;
    return {
      layer,
      x,
      y,
      radius: isCrystal ? 3.2 + rand() * 2.5 : 2.1 + rand() * 2.1,
      vy: (26 + rand() * 24) * speedScale,
      vx: (wind * 20 + (rand() - 0.5) * 12) * speedScale,
      driftX: 0,
      driftY: 0,
      swayAmp: 12 + rand() * 16,
      swayFreq: 0.65 + rand() * 0.6,
      swayPhase: rand() * Math.PI * 2,
      swayHarmonic: 0.35 + rand() * 0.5,
      angle: rand() * Math.PI * 2,
      spin: (rand() - 0.5) * 0.95,
      alpha: isCrystal ? 0.56 + rand() * 0.36 : 0.48 + rand() * 0.34,
      crystal: isCrystal,
    };
  }
  return {
    layer,
    x,
    y,
    radius: 6.5 + rand() * 6.5,
    vy: (44 + rand() * 32) * speedScale,
    vx: (wind * 32 + (rand() - 0.5) * 18) * speedScale,
    driftX: 0,
    driftY: 0,
    swayAmp: 18 + rand() * 22,
    swayFreq: 0.5 + rand() * 0.45,
    swayPhase: rand() * Math.PI * 2,
    swayHarmonic: 0.3 + rand() * 0.4,
    angle: 0,
    spin: 0,
    alpha: 0.34 + rand() * 0.34,
    crystal: false,
  };
}

export const createSnowScene: EffectFactory = (
  config: PromoEffectConfig,
  runtime: EffectRuntime,
): EffectScene => {
  let width = Math.max(1, runtime.width);
  let height = Math.max(1, runtime.height);
  const density = Math.max(0.2, Math.min(2.5, config.density ?? 1));
  const speed = Math.max(0.2, Math.min(2.5, config.speed ?? 1));
  const wind = Math.max(-2.5, Math.min(2.5, config.wind ?? 0.28));
  const baseRgb: [number, number, number] = runtime.isLight ? [108, 152, 208] : [236, 245, 255];
  const rgb = hexToRgb(config.tint, baseRgb);
  const sprites = buildSnowSprites(rgb, runtime.isLight);
  const flakes: Snowflake[] = [];

  const targetCount = (w: number, h: number) =>
    Math.max(58, Math.min(200, Math.round(((w * h) / 1950) * density * runtime.quality)));

  const populate = (scatterY: boolean) => {
    const count = targetCount(width, height);
    flakes.length = 0;
    const farCount = Math.round(count * 0.46);
    const midCount = Math.round(count * 0.4);
    const nearCount = Math.max(6, count - farCount - midCount);
    for (let i = 0; i < farCount; i++)
      flakes.push(spawnFlake(0, width, height, speed, wind, scatterY));
    for (let i = 0; i < midCount; i++)
      flakes.push(spawnFlake(1, width, height, speed, wind, scatterY));
    for (let i = 0; i < nearCount; i++)
      flakes.push(spawnFlake(2, width, height, speed, wind, scatterY));
  };

  populate(true);

  const resize = (nextW: number, nextH: number) => {
    const prevW = width;
    const prevH = height;
    width = Math.max(1, nextW);
    height = Math.max(1, nextH);
    if (Math.abs(targetCount(width, height) - flakes.length) > 18) {
      populate(true);
      return;
    }
    const sx = width / prevW;
    const sy = height / prevH;
    for (const f of flakes) {
      f.x *= sx;
      f.y *= sy;
    }
  };

  const step = (dt: number, elapsed: number, pointer: PointerField) => {
    const gust = Math.sin(elapsed * 0.32) * 8 + Math.sin(elapsed * 0.87) * 3.5;
    const damp = Math.exp(-3.1 * dt);
    const pointerSpeed = Math.hypot(pointer.vx, pointer.vy);
    const wakeRadius = 138;
    const wakeRadiusSq = wakeRadius * wakeRadius;

    for (const f of flakes) {
      const layerGain = f.layer === 0 ? 0.35 : f.layer === 1 ? 0.85 : 1.3;
      const sway =
        Math.sin(elapsed * f.swayFreq + f.swayPhase) * f.swayAmp +
        Math.sin(elapsed * f.swayFreq * 1.9 + f.swayPhase * 1.7) * f.swayAmp * f.swayHarmonic;

      if (pointer.inside) {
        const dx = f.x - pointer.x;
        const dy = f.y - pointer.y;
        const distSq = dx * dx + dy * dy;
        if (distSq < wakeRadiusSq && distSq > 1) {
          const dist = Math.sqrt(distSq);
          const falloff = (1 - dist / wakeRadius) ** 2;
          const nx = dx / dist;
          const ny = dy / dist;
          const swirlSign = pointer.vx >= 0 ? 1 : -1;
          const swirlForce = (42 + Math.min(260, pointerSpeed * 0.28)) * falloff * layerGain;
          f.driftX +=
            (-ny * swirlSign * swirlForce +
              pointer.vx * 0.22 * falloff * layerGain +
              nx * 24 * falloff) *
            dt;
          f.driftY +=
            (nx * swirlSign * swirlForce * 0.65 +
              pointer.vy * 0.18 * falloff * layerGain +
              ny * 18 * falloff) *
            dt;
        }
      }

      f.driftX *= damp;
      f.driftY *= damp;
      f.x += (f.vx + gust * layerGain + sway * 0.42 + f.driftX) * dt;
      f.y += (f.vy + f.driftY) * dt;
      f.angle += (f.spin + f.driftX * 0.015) * dt;

      if (f.y > height + 22) {
        const fresh = spawnFlake(f.layer, width, height, speed, wind, false);
        f.x = fresh.x;
        f.y = fresh.y;
        f.driftX = 0;
        f.driftY = 0;
      } else if (f.x < -34) {
        f.x = width + 26;
      } else if (f.x > width + 34) {
        f.x = -26;
      }
    }
  };

  const draw = (ctx: CanvasRenderingContext2D) => {
    const [r, g, b] = rgb;
    for (const f of flakes) {
      ctx.globalAlpha = f.alpha;
      if (f.layer === 0) {
        ctx.fillStyle = `rgb(${r},${g},${b})`;
        ctx.beginPath();
        ctx.arc(f.x, f.y, f.radius, 0, Math.PI * 2);
        ctx.fill();
        continue;
      }
      if (f.layer === 2 && sprites.bokeh) {
        const size = f.radius * 2.2;
        ctx.drawImage(sprites.bokeh, f.x - size * 0.5, f.y - size * 0.5, size, size);
        continue;
      }
      if (f.crystal && sprites.crystal) {
        const size = f.radius * 3.1;
        ctx.save();
        ctx.translate(f.x, f.y);
        ctx.rotate(f.angle);
        ctx.drawImage(sprites.crystal, -size * 0.5, -size * 0.5, size, size);
        ctx.restore();
      } else if (sprites.soft) {
        const size = f.radius * 2.8;
        ctx.drawImage(sprites.soft, f.x - size * 0.5, f.y - size * 0.5, size, size);
      }
    }
    ctx.globalAlpha = 1;
  };

  return { resize, step, draw };
};
