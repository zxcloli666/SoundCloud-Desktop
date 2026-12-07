import { useSyncExternalStore } from 'react';
import { useSlice } from '../core';
import type { PerfMode, PerfView } from '../core/gen/rpc';

const DEFAULT_PERF: PerfView = {
  perfMode: 'beauty',
  software: false,
  light: false,
  glow: true,
  blurScale: 1,
  crateMaxLayers: 5,
  authStarRatio: 1,
  trayStockOpacity: 0.82,
};

function samePerf(a: PerfView, b: PerfView): boolean {
  return (
    a.perfMode === b.perfMode &&
    a.software === b.software &&
    a.light === b.light &&
    a.glow === b.glow &&
    a.blurScale === b.blurScale &&
    a.crateMaxLayers === b.crateMaxLayers &&
    a.authStarRatio === b.authStarRatio &&
    a.trayStockOpacity === b.trayStockOpacity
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
  const blur = (px: number) => Math.round(px * perf.blurScale);
  return {
    perfMode: perf.perfMode,
    software: perf.software,
    reduced,
    light: perf.light,
    glow: perf.glow,
    blurScale: perf.blurScale,
    canvasAllowed,
    blur,
  };
}
