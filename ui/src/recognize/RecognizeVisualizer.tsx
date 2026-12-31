import { memo, useEffect, useRef } from 'react';
import { listenStream, usePageVisible, useVisibleRaf } from '../core';
import { usePerfGates, useReducedMotion } from '../ui';
import { RECOGNIZE_BANDS, RECOGNIZE_LEVEL_BYTES, type RecognizePhase } from './types';

type Props = {
  phase: RecognizePhase;
  actionLabel: string;
  onToggle: () => void;
};

function parseCssTriplet(
  raw: string,
  fallback: [number, number, number],
): [number, number, number] {
  const parts = raw
    .trim()
    .split(/[\s,]+/)
    .map(Number)
    .filter((n) => Number.isFinite(n));
  if (parts.length >= 3) {
    return [parts[0] ?? fallback[0], parts[1] ?? fallback[1], parts[2] ?? fallback[2]];
  }
  return fallback;
}

export const RecognizeVisualizer = memo(function RecognizeVisualizer({
  phase,
  actionLabel,
  onToggle,
}: Props) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const ctxRef = useRef<CanvasRenderingContext2D | null>(null);
  const dprRef = useRef(1);
  const targetBandsRef = useRef<Float32Array>(new Float32Array(RECOGNIZE_BANDS));
  const smoothBandsRef = useRef<Float32Array>(new Float32Array(RECOGNIZE_BANDS));
  const targetRmsRef = useRef(0);
  const smoothRmsRef = useRef(0);
  const lastPacketRef = useRef(0);
  const colorsRef = useRef<{ accent: [number, number, number]; ink: [number, number, number] }>({
    accent: [255, 85, 0],
    ink: [255, 255, 255],
  });

  const active = phase === 'listening' || phase === 'matching';
  const visible = usePageVisible();
  const gates = usePerfGates();
  const reducedMotion = useReducedMotion();
  const useCanvas = gates.canvasAllowed && !reducedMotion;

  useEffect(() => {
    if (!active || !visible || !useCanvas) {
      targetBandsRef.current.fill(0);
      targetRmsRef.current = 0;
      return;
    }
    const onLevel = (buf: ArrayBuffer) => {
      if (buf.byteLength < 4) return;
      const view = new DataView(buf);
      const bands = targetBandsRef.current;
      const count = Math.min(RECOGNIZE_BANDS, Math.floor(buf.byteLength / 4));
      for (let i = 0; i < count; i += 1) {
        const val = view.getFloat32(i * 4, true);
        bands[i] = Number.isFinite(val) ? Math.max(0, Math.min(1, val)) : 0;
      }
      if (buf.byteLength >= RECOGNIZE_LEVEL_BYTES) {
        const rms = view.getFloat32(RECOGNIZE_BANDS * 4, true);
        targetRmsRef.current = Number.isFinite(rms) ? Math.max(0, Math.min(1, rms)) : 0;
      } else {
        let sum = 0;
        for (let i = 0; i < count; i += 1) sum += bands[i] ?? 0;
        targetRmsRef.current = count > 0 ? sum / count : 0;
      }
      lastPacketRef.current = performance.now();
    };
    return listenStream('recognize.level', onLevel);
  }, [active, visible, useCanvas]);

  useEffect(() => {
    if (!useCanvas) return;
    const canvas = canvasRef.current;
    if (!canvas) return;
    ctxRef.current = canvas.getContext('2d');
    const readColors = () => {
      const style = getComputedStyle(canvas);
      colorsRef.current = {
        accent: parseCssTriplet(style.getPropertyValue('--accent-rgb'), [255, 85, 0]),
        ink: parseCssTriplet(style.getPropertyValue('--ink'), [255, 255, 255]),
      };
    };
    readColors();
    const resize = () => {
      const rect = canvas.getBoundingClientRect();
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      dprRef.current = dpr;
      canvas.width = Math.max(1, Math.round(rect.width * dpr));
      canvas.height = Math.max(1, Math.round(rect.height * dpr));
    };
    resize();
    const ro = new ResizeObserver(() => {
      resize();
      readColors();
    });
    ro.observe(canvas);
    return () => {
      ro.disconnect();
      ctxRef.current = null;
    };
  }, [useCanvas]);

  useVisibleRaf(useCanvas && active, (now) => {
    const canvas = canvasRef.current;
    const ctx = ctxRef.current;
    if (!canvas || !ctx) return;
    const dpr = dprRef.current;
    const w = canvas.width / dpr;
    const h = canvas.height / dpr;
    const cx = w / 2;
    const cy = h / 2;
    const baseRadius = Math.min(w, h) * 0.27;
    const maxBar = Math.min(w, h) * 0.17;
    const stale = now - lastPacketRef.current > 450;

    const target = targetBandsRef.current;
    const smooth = smoothBandsRef.current;
    const t = now * 0.0028;

    const targetRms = stale ? 0.14 + 0.06 * Math.sin(t * 1.4) : targetRmsRef.current;
    smoothRmsRef.current += (targetRms - smoothRmsRef.current) * 0.16;
    const rms = smoothRmsRef.current;

    for (let i = 0; i < RECOGNIZE_BANDS; i += 1) {
      const idleWave =
        0.12 + 0.1 * Math.sin(t * 1.8 + i * 0.42) + 0.05 * Math.cos(t * 1.1 - i * 0.25);
      const wanted = stale ? Math.max(0.04, idleWave) : Math.max(0.05, target[i] ?? 0);
      const prev = smooth[i] ?? 0;
      const rate = wanted > prev ? 0.34 : 0.12;
      smooth[i] = prev + (wanted - prev) * rate;
    }

    const [ar, ag, ab] = colorsRef.current.accent;
    const [ir, ig, ib] = colorsRef.current.ink;

    ctx.save();
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    const pulseCount = phase === 'matching' ? 3 : 2;
    for (let p = 0; p < pulseCount; p += 1) {
      const progress = (now * 0.00055 + p / pulseCount) % 1;
      const radius = baseRadius + progress * (maxBar * 1.45) + rms * 10;
      const alpha = (1 - progress) * (phase === 'matching' ? 0.28 : 0.22);
      ctx.beginPath();
      ctx.arc(cx, cy, radius, 0, Math.PI * 2);
      ctx.strokeStyle = `rgba(${ar}, ${ag}, ${ab}, ${alpha.toFixed(3)})`;
      ctx.lineWidth = 1.5;
      ctx.stroke();
    }

    const step = (Math.PI * 2) / RECOGNIZE_BANDS;
    ctx.lineCap = 'round';
    ctx.lineWidth = 3.2;

    for (let i = 0; i < RECOGNIZE_BANDS; i += 1) {
      const angle = i * step - Math.PI / 2 + (phase === 'matching' ? now * 0.0007 : 0);
      const level = smooth[i] ?? 0;
      const len = 6 + level * maxBar;
      const inner = baseRadius + 6;
      const outer = inner + len;
      const cos = Math.cos(angle);
      const sin = Math.sin(angle);
      const alpha = 0.28 + level * 0.72;
      ctx.beginPath();
      ctx.moveTo(cx + cos * inner, cy + sin * inner);
      ctx.lineTo(cx + cos * outer, cy + sin * outer);
      ctx.strokeStyle =
        level > 0.35
          ? `rgba(${ar}, ${ag}, ${ab}, ${alpha.toFixed(3)})`
          : `rgba(${ir}, ${ig}, ${ib}, ${(alpha * 0.55).toFixed(3)})`;
      ctx.stroke();
    }

    ctx.restore();
  });

  return (
    <div
      className="rec-vis"
      data-ui="recognize-visualizer"
      data-phase={phase}
      data-active={active || undefined}
    >
      {useCanvas && <canvas ref={canvasRef} className="rec-vis__canvas" aria-hidden="true" />}
      <button
        type="button"
        className="rec-vis__orb"
        data-active={active || undefined}
        aria-label={actionLabel}
        onClick={onToggle}
      >
        <span className="rec-vis__ring" aria-hidden="true" />
        <RecognizeGlyph size={28} />
      </button>
    </div>
  );
});

export function RecognizeGlyph({ size = 18 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M12 3v18" />
      <path d="M8 7v10" />
      <path d="M16 7v10" />
      <path d="M4 10v4" />
      <path d="M20 10v4" />
    </svg>
  );
}
