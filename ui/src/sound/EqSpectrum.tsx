import { memo, useEffect, useRef } from 'react';
import { usePerfGates } from '../ui';
import { watchEffectFrames } from './effectClock';

const BARS = 40;
const GAP = 2;
const MAX_DPR = 2;
const REACH = 0.82;

export const EqSpectrum = memo(function EqSpectrum() {
  const ref = useRef<HTMLCanvasElement>(null);
  const animated = usePerfGates().canvasAllowed;

  useEffect(() => {
    const canvas = ref.current;
    const ctx = canvas?.getContext('2d');
    if (!canvas || !ctx || !animated) return;
    const heights = new Float32Array(BARS);
    const fit = () => {
      const dpr = Math.min(MAX_DPR, window.devicePixelRatio || 1);
      canvas.width = Math.round(canvas.clientWidth * dpr);
      canvas.height = Math.round(canvas.clientHeight * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(canvas);
    const stop = watchEffectFrames(({ bins, size, ink }) => {
      const w = canvas.clientWidth;
      const h = canvas.clientHeight;
      if (w <= 0 || h <= 0) return;
      const step = w / BARS;
      ctx.clearRect(0, 0, w, h);
      ctx.fillStyle = `rgba(${ink},0.09)`;
      for (let i = 0; i < BARS; i += 1) {
        const level = size > 0 ? (bins[Math.floor((i / BARS) * size)] ?? 0) : 0;
        heights[i] = (heights[i] ?? 0) + (Math.min(1, level) - (heights[i] ?? 0)) * 0.3;
        const tall = Math.max(1, (heights[i] ?? 0) * h * REACH);
        ctx.fillRect(i * step + GAP / 2, h - tall, step - GAP, tall);
      }
    });
    return () => {
      observer.disconnect();
      stop();
    };
  }, [animated]);

  return <canvas ref={ref} aria-hidden="true" className="sound-plot__spectrum" />;
});
