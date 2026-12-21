import { useSyncExternalStore } from 'react';
import { useSlice } from '../core';
import type { PerfMode, PerfView } from '../core/gen/rpc';

const DEFAULT_PERF: PerfView = {
  perf_mode: 'beauty',
  software: false,
  light: false,
  glow: true,
  blur_scale: 1,
  crate_max_layers: 5,
  auth_star_ratio: 1,
  tray_stock_opacity: 0.82,
};

function samePerf(a: PerfView, b: PerfView): boolean {
  return (
    a.perf_mode === b.perf_mode &&
    a.software === b.software &&
    a.light === b.light &&
    a.glow === b.glow &&
    a.blur_scale === b.blur_scale &&
    a.crate_max_layers === b.crate_max_layers &&
    a.auth_star_ratio === b.auth_star_ratio &&
    a.tray_stock_opacity === b.tray_stock_opacity
  );
}

function subscribeReducedMotion(listener: () => void): () => void {
  if (typeof window === 'undefined') return () => {};
  const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
  mq.addEventListener('change', listener);
  return () => mq.removeEventListener('change', listener);
}

function readReducedMotion(): boolean {
  if (typeof window === 'undefined') return false;
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

export function useReducedMotion(): boolean {
  return useSyncExternalStore(subscribeReducedMotion, readReducedMotion, () => false);
}

export type PerfGates = {
  perfMode: PerfMode;
  software: boolean;
  reduced: boolean;
  light: boolean;
  glow: boolean;
  blurScale: number;
  canvasAllowed: boolean;
  blur: (px: number) => number;
};

export function usePerfGates(): PerfGates {
  const perf = useSlice('ui.perf', (p) => p ?? DEFAULT_PERF, samePerf);
  const reduced = useReducedMotion();
  const canvasAllowed = !perf.light && !reduced;
  const blur = (px: number) => Math.round(px * perf.blur_scale);
  return {
    perfMode: perf.perf_mode,
    software: perf.software,
    reduced,
    light: perf.light,
    glow: perf.glow,
    blurScale: perf.blur_scale,
    canvasAllowed,
    blur,
  };
}
