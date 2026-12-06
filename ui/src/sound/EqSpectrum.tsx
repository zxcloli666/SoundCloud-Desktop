import { memo, useEffect, useRef } from 'react';
import * as socket from '../core/socket';

const BARS = 40;

export const EqSpectrum = memo(function EqSpectrum({ active }: { active: boolean }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    if (!active) return;
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const smoothed = new Float32Array(BARS);
    let latest: Float32Array | null = null;
    let raf = 0;
    let unlisten: (() => void) | null = null;

    const paint = () => {
      raf = 0;
      if (document.visibilityState === 'hidden') return;
      const w = canvas.clientWidth;
      const h = canvas.clientHeight;
      if (w <= 0 || h <= 0) return;
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
        canvas.width = Math.round(w * dpr);
        canvas.height = Math.round(h * dpr);
      }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);

      const accent =
        getComputedStyle(document.documentElement).getPropertyValue('--color-accent').trim() ||
        '#ff5500';
      ctx.fillStyle = accent;

      const step = w / BARS;
      const barW = Math.max(2, step - 3);
      let moving = false;
      for (let i = 0; i < BARS; i += 1) {
        const src = latest && i < latest.length ? (latest[i] ?? 0) : 0;
        const next = src > smoothed[i]! ? src : smoothed[i]! * 0.86;
        smoothed[i] = next < 0.004 ? 0 : next;
        if (smoothed[i]! > 0.004) moving = true;
        const barH = Math.max(1, Math.min(1, smoothed[i]!) * (h - 10));
        ctx.globalAlpha = 0.25 + smoothed[i]! * 0.5;
        ctx.fillRect(i * step + 1.5, h - barH, barW, barH);
      }
      ctx.globalAlpha = 1;
      if (moving) raf = requestAnimationFrame(paint);
    };

    const startStream = () => {
      if (document.visibilityState === 'hidden' || unlisten) return;
      unlisten = socket.listenStream('player.spectrum', (buf) => {
        if (document.visibilityState === 'hidden') return;
        const count = Math.floor(buf.byteLength / 4);
        if (count > 0) {
          latest = new Float32Array(buf, 0, count);
          if (!raf) raf = requestAnimationFrame(paint);
        }
      });
    };

    const stopStream = () => {
      if (unlisten) {
        unlisten();
        unlisten = null;
      }
      if (raf) {
        cancelAnimationFrame(raf);
        raf = 0;
      }
    };

    const onVis = () => {
      if (document.visibilityState === 'hidden') stopStream();
      else startStream();
    };

    startStream();
    document.addEventListener('visibilitychange', onVis);
    return () => {
      document.removeEventListener('visibilitychange', onVis);
      stopStream();
    };
  }, [active]);

  return <canvas ref={canvasRef} className="sound-spectrum" aria-hidden="true" />;
});
