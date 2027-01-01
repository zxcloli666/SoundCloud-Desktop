import { memo, useEffect, useRef } from 'react';
import { isPageVisible, startVisibleRaf, useSlice } from '../core';
import { useMobilePlayerOpen } from '../player/mobilePlayerOpen';
import { usePerfGates } from '../ui';
import './StarsBackdrop.css';

type Star = {
  x: number;
  y: number;
  r: number;
  baseAlpha: number;
  speed: number;
  phase: number;
  driftY: number;
  tinted: boolean;
};

const STAR_COUNT = 84;
const FRAME_INTERVAL_MS = 33;

function createStars(count: number): Star[] {
  let seed = 133742;
  const rand = () => {
    seed = (seed * 1664525 + 1013904223) >>> 0;
    return seed / 0xffffffff;
  };
  const stars: Star[] = [];
  for (let i = 0; i < count; i += 1) {
    const tier = i % 3;
    stars.push({
      x: rand(),
      y: rand(),
      r:
        tier === 0 ? 0.65 + rand() * 0.55 : tier === 1 ? 0.95 + rand() * 0.7 : 1.35 + rand() * 0.85,
      baseAlpha:
        tier === 0
          ? 0.18 + rand() * 0.22
          : tier === 1
            ? 0.28 + rand() * 0.28
            : 0.42 + rand() * 0.32,
      speed: 0.4 + rand() * 1.15,
      phase: rand() * Math.PI * 2,
      driftY: (0.0012 + rand() * 0.0024) * (tier + 1) * 0.5,
      tinted: rand() > 0.74,
    });
  }
  return stars;
}

export const StarsBackdrop = memo(function StarsBackdrop() {
  const enabled = useSlice('settings.desktop', (s) => s?.show_stars_background ?? true);
  const scheme = useSlice('themes.look', (l) => l?.scheme ?? 'dark');
  const gates = usePerfGates();
  const mobilePlayerOpen = useMobilePlayerOpen();
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  const active =
    enabled && gates.canvasAllowed && !gates.light && !gates.reduced && scheme !== 'white';

  useEffect(() => {
    if (!active || mobilePlayerOpen) return;
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d', { alpha: true });
    if (!ctx) return;

    const stars = createStars(STAR_COUNT);
    let cssW = window.innerWidth;
    let cssH = window.innerHeight;
    let dpr = Math.min(window.devicePixelRatio || 1, 2);

    const resize = () => {
      cssW = Math.max(1, window.innerWidth);
      cssH = Math.max(1, window.innerHeight);
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.floor(cssW * dpr);
      canvas.height = Math.floor(cssH * dpr);
      canvas.style.width = `${cssW}px`;
      canvas.style.height = `${cssH}px`;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };
    resize();
    window.addEventListener('resize', resize);

    let lastDraw = 0;
    const stopRaf = startVisibleRaf((now) => {
      if (!isPageVisible() || now - lastDraw < FRAME_INTERVAL_MS) return;
      const dt = lastDraw > 0 ? Math.min(0.1, (now - lastDraw) / 1000) : 0.016;
      lastDraw = now;
      const sec = now / 1000;

      ctx.clearRect(0, 0, cssW, cssH);
      for (let i = 0; i < stars.length; i += 1) {
        const s = stars[i]!;
        s.y -= s.driftY * dt;
        if (s.y < -0.02) s.y = 1.02;
        const twinkle = 0.45 + 0.55 * Math.sin(sec * s.speed + s.phase);
        const alpha = s.baseAlpha * twinkle;
        const px = s.x * cssW;
        const py = s.y * cssH;

        if (s.r > 1.45 && alpha > 0.35) {
          const glow = ctx.createRadialGradient(px, py, 0, px, py, s.r * 3.8);
          glow.addColorStop(
            0,
            s.tinted
              ? `rgba(196, 214, 255, ${(alpha * 0.45).toFixed(3)})`
              : `rgba(255, 255, 255, ${(alpha * 0.38).toFixed(3)})`,
          );
          glow.addColorStop(1, 'rgba(255, 255, 255, 0)');
          ctx.fillStyle = glow;
          ctx.beginPath();
          ctx.arc(px, py, s.r * 3.8, 0, Math.PI * 2);
          ctx.fill();
        }

        ctx.fillStyle = s.tinted
          ? `rgba(210, 226, 255, ${alpha.toFixed(3)})`
          : `rgba(255, 255, 255, ${alpha.toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(px, py, s.r, 0, Math.PI * 2);
        ctx.fill();
      }
    });

    return () => {
      stopRaf();
      window.removeEventListener('resize', resize);
    };
  }, [active, mobilePlayerOpen]);

  if (!active) return null;

  return (
    <div className="sh-stars" data-ui="stars-backdrop" aria-hidden="true">
      <canvas ref={canvasRef} className="sh-stars__canvas" />
    </div>
  );
});
