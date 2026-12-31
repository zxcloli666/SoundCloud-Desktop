import { startVisibleRaf } from '../../core';
import type { PointerField, PromoEffectConfig } from '../types';
import { createEffectScene } from './index';
import type { EffectScene } from './types';

export type EffectEngineOptions = {
  canvas: HTMLCanvasElement;
  config: PromoEffectConfig;
  pointerRef: { current: PointerField };
  animate: boolean;
  isLight: boolean;
  quality: number;
};

export function mountEffectEngine(opts: EffectEngineOptions): () => void {
  const { canvas, config, pointerRef, animate, isLight, quality } = opts;
  const ctx = canvas.getContext('2d');
  if (!ctx || config.kind === 'none') return () => {};

  let width = 1;
  let height = 1;
  let dpr = 1;
  let scene: EffectScene | null = null;

  const syncSize = () => {
    const rect = canvas.getBoundingClientRect();
    const nextW = Math.max(1, Math.round(rect.width));
    const nextH = Math.max(1, Math.round(rect.height));
    const nextDpr = Math.min(window.devicePixelRatio || 1, 2);
    if (nextW === width && nextH === height && nextDpr === dpr && scene) return;
    width = nextW;
    height = nextH;
    dpr = nextDpr;
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    if (!scene) {
      scene = createEffectScene(config, { width, height, isLight, quality });
    } else {
      scene.resize(width, height);
    }
    if (!animate && scene) {
      ctx.clearRect(0, 0, width, height);
      scene.draw(ctx);
    }
  };

  syncSize();

  const ro = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(syncSize) : null;
  ro?.observe(canvas);

  if (!animate) {
    return () => {
      ro?.disconnect();
      ctx.clearRect(0, 0, width, height);
    };
  }

  let lastTs = 0;
  let elapsed = 0;
  const stopRaf = startVisibleRaf(
    (now) => {
      if (!scene) return;
      const dt = lastTs === 0 ? 0.016 : Math.min(0.05, Math.max(0.001, (now - lastTs) / 1000));
      lastTs = now;
      elapsed += dt;
      const pointer = pointerRef.current;
      scene.step(dt, elapsed, pointer);
      pointer.vx *= Math.exp(-9 * dt);
      pointer.vy *= Math.exp(-9 * dt);
      ctx.clearRect(0, 0, width, height);
      scene.draw(ctx);
    },
    {
      onShow: () => {
        lastTs = 0;
      },
    },
  );

  return () => {
    stopRaf();
    ro?.disconnect();
    ctx.clearRect(0, 0, width, height);
  };
}
