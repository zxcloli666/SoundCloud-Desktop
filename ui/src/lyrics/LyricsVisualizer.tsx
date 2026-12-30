import { memo, useEffect, useRef } from 'react';
import {
  isPageVisible,
  listenStream,
  startVisibleRaf,
  subscribeVisibility,
  useSlice,
} from '../core';
import { subscribeVideoOpaque, usePerfGates, videoOpaqueIn } from '../ui';
import { drawTrapNation } from './drawTrapNation';
import './LyricsVisualizer.css';

const VIS_BINS = 64;
const FFT_FRAME_MS = 33;
const STALE_MS = 350;

function readAccentRgb(): [number, number, number] {
  if (typeof window === 'undefined') return [255, 85, 0];
  const raw = getComputedStyle(document.documentElement).getPropertyValue('--color-accent').trim();
  if (raw.startsWith('#')) {
    const hex = raw.slice(1);
    const full =
      hex.length === 3
        ? hex
            .split('')
            .map((c) => c + c)
            .join('')
        : hex;
    const r = Number.parseInt(full.slice(0, 2), 16);
    const g = Number.parseInt(full.slice(2, 4), 16);
    const b = Number.parseInt(full.slice(4, 6), 16);
    if (Number.isFinite(r) && Number.isFinite(g) && Number.isFinite(b)) return [r, g, b];
  }
  const m = raw.match(/(\d+)\s*[,\s]\s*(\d+)\s*[,\s]\s*(\d+)/);
  if (m?.[1] && m[2] && m[3]) return [+m[1], +m[2], +m[3]];
  return [255, 85, 0];
}

function isQuiet(): boolean {
  return !isPageVisible() || videoOpaqueIn() === 'player-view';
}

export const LyricsVisualizer = memo(function LyricsVisualizer() {
  const gates = usePerfGates();
  const themeKey = useSlice('themes.look', (l) => `${l?.accent ?? ''}:${l?.scheme ?? ''}`);
  const style = useSlice('settings.desktop', (s) => s?.lyrics_visualizer_style ?? 'bars');
  const styleRef = useRef(style);
  styleRef.current = style;
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const targetRef = useRef<Float32Array>(new Float32Array(VIS_BINS));
  const displayRef = useRef<Float32Array>(new Float32Array(VIS_BINS));
  const accentRef = useRef<[number, number, number]>([255, 85, 0]);

  useEffect(() => {
    void themeKey;
    accentRef.current = readAccentRgb();
  }, [themeKey]);

  useEffect(() => {
    if (!gates.canvasAllowed) return;
    const canvas = canvasRef.current;
    const wrap = wrapRef.current;
    if (!canvas || !wrap) return;
    const ctx = canvas.getContext('2d', { alpha: true });
    if (!ctx) return;

    accentRef.current = readAccentRgb();
    let dpr = Math.min(window.devicePixelRatio || 1, 2);
    let cssW = 0;
    let cssH = 0;
    let sampleXs: Float32Array | null = null;

    const buildSampleXs = () => {
      const xs = new Float32Array(VIS_BINS);
      for (let i = 0; i < VIS_BINS; i += 1) xs[i] = (i / (VIS_BINS - 1)) * cssW;
      sampleXs = xs;
    };

    const resize = () => {
      const r = wrap.getBoundingClientRect();
      cssW = Math.max(1, Math.floor(r.width));
      cssH = Math.max(1, Math.floor(r.height));
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.floor(cssW * dpr);
      canvas.height = Math.floor(cssH * dpr);
      canvas.style.width = `${cssW}px`;
      canvas.style.height = `${cssH}px`;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      buildSampleXs();
    };
    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(wrap);

    const smoothedBins = new Float32Array(VIS_BINS);

    const draw = () => {
      if (!isPageVisible()) return;
      ctx.clearRect(0, 0, cssW, cssH);
      if (!sampleXs || sampleXs.length !== VIS_BINS) buildSampleXs();
      const xs = sampleXs;
      if (!xs) return;

      const display = displayRef.current;
      const accent = accentRef.current;

      if (styleRef.current === 'trap_nation') {
        drawTrapNation(ctx, cssW, cssH, display, accent, gates.glow);
        return;
      }

      smoothedBins[0] = ((display[0] ?? 0) * 3 + (display[1] ?? 0)) * 0.25;
      smoothedBins[VIS_BINS - 1] =
        ((display[VIS_BINS - 1] ?? 0) * 3 + (display[VIS_BINS - 2] ?? 0)) * 0.25;
      for (let i = 1; i < VIS_BINS - 1; i += 1) {
        smoothedBins[i] =
          (display[i - 1] ?? 0) * 0.25 + (display[i] ?? 0) * 0.5 + (display[i + 1] ?? 0) * 0.25;
      }

      const baseY = cssH - 6;
      const maxAmp = cssH * 0.78;
      let peak = 0;
      for (let i = 0; i < VIS_BINS; i += 1) {
        const v = display[i] ?? 0;
        if (v > peak) peak = v;
      }

      const tracePath = (ampScale: number) => {
        ctx.beginPath();
        ctx.moveTo(xs[0] ?? 0, baseY - (smoothedBins[0] ?? 0) * maxAmp * ampScale);
        for (let i = 0; i < VIS_BINS - 1; i += 1) {
          const xA = xs[i] ?? 0;
          const xB = xs[i + 1] ?? 0;
          const yA = baseY - (smoothedBins[i] ?? 0) * maxAmp * ampScale;
          const yB = baseY - (smoothedBins[i + 1] ?? 0) * maxAmp * ampScale;
          ctx.quadraticCurveTo(xA, yA, (xA + xB) * 0.5, (yA + yB) * 0.5);
        }
        ctx.lineTo(
          xs[VIS_BINS - 1] ?? cssW,
          baseY - (smoothedBins[VIS_BINS - 1] ?? 0) * maxAmp * ampScale,
        );
      };

      const fillGrad = ctx.createLinearGradient(0, 0, 0, cssH);
      fillGrad.addColorStop(0, `rgba(${accent[0]}, ${accent[1]}, ${accent[2]}, 0)`);
      fillGrad.addColorStop(
        0.5,
        `rgba(${accent[0]}, ${accent[1]}, ${accent[2]}, ${(0.18 * Math.min(1, peak * 1.3)).toFixed(3)})`,
      );
      fillGrad.addColorStop(
        1,
        `rgba(${accent[0]}, ${accent[1]}, ${accent[2]}, ${(0.32 * Math.min(1, peak * 1.3)).toFixed(3)})`,
      );

      tracePath(1.0);
      ctx.lineTo(cssW, baseY);
      ctx.lineTo(0, baseY);
      ctx.closePath();
      ctx.fillStyle = fillGrad;
      ctx.fill();

      const drawStroke = (
        ampScale: number,
        alphaMul: number,
        hueAccent: boolean,
        lineW: number,
      ) => {
        tracePath(ampScale);
        const [rC, gC, bC] = hueAccent ? accent : [255, 255, 255];
        const peakAlpha = (0.45 + 0.4 * Math.min(1, peak)) * alphaMul;
        ctx.lineCap = 'round';
        ctx.lineJoin = 'round';
        if (gates.glow) {
          ctx.lineWidth = lineW * 5.2;
          ctx.strokeStyle = `rgba(${rC}, ${gC}, ${bC}, ${(peakAlpha * 0.13).toFixed(3)})`;
          ctx.stroke();
          ctx.lineWidth = lineW * 2.4;
          ctx.strokeStyle = `rgba(${rC}, ${gC}, ${bC}, ${(peakAlpha * 0.28).toFixed(3)})`;
          ctx.stroke();
        }
        ctx.lineWidth = lineW;
        ctx.strokeStyle = `rgba(${rC}, ${gC}, ${bC}, ${peakAlpha.toFixed(3)})`;
        ctx.stroke();
      };

      drawStroke(1.0, 1.0, true, 2.4);
      drawStroke(0.78, 0.5, false, 1.2);
    };

    let stopRaf: (() => void) | null = null;
    let stopStream: (() => void) | null = null;
    let lastEventTs = 0;
    let lastDecayTs = performance.now();
    let lastDrawTs = 0;
    const drawEveryMs = gates.glow ? 0 : FFT_FRAME_MS;

    const stopLoop = () => {
      if (stopRaf) {
        stopRaf();
        stopRaf = null;
      }
    };

    const ensureLoop = () => {
      if (stopRaf || !isPageVisible()) return;
      lastDecayTs = performance.now();
      stopRaf = startVisibleRaf(
        (ts) => {
          const dt = Math.min(0.05, Math.max(0, (ts - lastDecayTs) / 1000));
          lastDecayTs = ts;
          const target = targetRef.current;
          const display = displayRef.current;
          if (ts - lastEventTs > STALE_MS) target.fill(0);
          const attack = 1 - Math.exp(-dt * 18);
          const release = 1 - Math.exp(-dt * 5);
          let any = false;
          for (let i = 0; i < VIS_BINS; i += 1) {
            const tv = target[i] ?? 0;
            const dv = display[i] ?? 0;
            const k = tv > dv ? attack : release;
            const next = dv + (tv - dv) * k;
            display[i] = next;
            if (next > 1e-3 || tv > 1e-3) any = true;
          }
          if (!any || ts - lastDrawTs >= drawEveryMs) {
            draw();
            lastDrawTs = ts;
          }
          if (!any) stopLoop();
        },
        { onHide: stopLoop },
      );
    };

    const onSpectrum = (buf: ArrayBuffer) => {
      if (isQuiet() || buf.byteLength < 4) return;
      const view = new DataView(buf);
      const count = Math.min(VIS_BINS, Math.floor(buf.byteLength / 4));
      const target = targetRef.current;
      for (let i = 0; i < count; i += 1) {
        target[i] = view.getFloat32(i * 4, true);
      }
      lastEventTs = performance.now();
      ensureLoop();
    };

    const syncStream = () => {
      const quiet = isQuiet();
      wrap.style.opacity = quiet ? '0' : '1';
      if (quiet) {
        if (stopStream) {
          stopStream();
          stopStream = null;
        }
        targetRef.current.fill(0);
        if (!isPageVisible()) {
          stopLoop();
          displayRef.current.fill(0);
        } else {
          ensureLoop();
        }
        return;
      }
      if (!stopStream) {
        stopStream = listenStream('player.spectrum', onSpectrum);
      }
    };

    syncStream();
    const stopVis = subscribeVisibility(syncStream);
    const stopVideo = subscribeVideoOpaque(syncStream);

    return () => {
      stopLoop();
      if (stopStream) stopStream();
      stopVis();
      stopVideo();
      ro.disconnect();
    };
  }, [gates.canvasAllowed, gates.glow]);

  if (!gates.canvasAllowed) return null;

  return (
    <div ref={wrapRef} data-ui="lyrics-visualizer" className="ly-vis" aria-hidden="true">
      <canvas ref={canvasRef} className="ly-vis__canvas" />
    </div>
  );
});
