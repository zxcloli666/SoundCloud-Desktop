import { memo, useEffect, useRef } from 'react';
import { startVisibleInterval, usePageVisible } from '../core/visibility';
import { onVoiceLevel, SPEECH, shapeLevel } from './level';
import './voice.css';

const BAR = 3;
const GAP = 2;
const STEP = BAR + GAP;
const THROTTLE_MS = 28;
const IDLE_MS = 200;

export const Waveform = memo(function Waveform({
  width,
  height,
  input,
}: {
  width: number;
  height: number;
  input?: string | null;
}) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const visible = usePageVisible();

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const dpr = window.devicePixelRatio || 1;
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    const count = Math.max(1, Math.floor(width / STEP));
    const bars = new Float32Array(count);
    const accent =
      getComputedStyle(document.documentElement).getPropertyValue('--color-accent').trim() ||
      '#ff5500';

    const draw = () => {
      ctx.clearRect(0, 0, width, height);
      ctx.fillStyle = accent;
      const mid = height / 2;
      for (let i = 0; i < count; i++) {
        const value = bars[i] ?? 0;
        const h = Math.max(2, value * (height - 2));
        const x = i * STEP;
        const y = mid - h / 2;
        const r = Math.min(BAR / 2, h / 2);
        ctx.globalAlpha = 0.25 + 0.75 * (i / count);
        ctx.beginPath();
        ctx.roundRect(x, y, BAR, h, r);
        ctx.fill();
      }
      ctx.globalAlpha = 1;
    };

    draw();
    if (!visible) return;

    let lastPush = 0;
    let lastLevel = 0;

    const push = (next: number) => {
      bars.copyWithin(0, 1);
      bars[count - 1] = next;
      draw();
    };

    const off = onVoiceLevel((ev) => {
      if (input ? ev.input !== input : ev.input === SPEECH) return;
      const now = performance.now();
      lastLevel = now;
      if (now - lastPush < THROTTLE_MS) return;
      lastPush = now;
      push(shapeLevel(ev.rms));
    });

    const stopIdle = startVisibleInterval(() => {
      if (performance.now() - lastLevel > IDLE_MS) {
        let nonZero = false;
        for (let i = 0; i < count; i++) {
          if ((bars[i] ?? 0) > 0) {
            nonZero = true;
            break;
          }
        }
        if (nonZero) push(0);
      }
    }, 100);

    return () => {
      off();
      stopIdle();
    };
  }, [width, height, input, visible]);

  return (
    <canvas ref={canvasRef} aria-hidden="true" className="vx-wave" style={{ width, height }} />
  );
});
