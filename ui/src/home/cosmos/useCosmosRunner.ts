import { type RefObject, useCallback, useEffect, useRef } from 'react';
import { startVisibleRaf } from '../../core';
import { usePerfGates } from '../../ui';
import { CosmosSimulation, type CosmosTuning } from './cosmosPhysics';
import type { CosmosAnchor, CosmosCluster, CosmosStar } from './types';

type UseCosmosRunnerArgs = {
  wrapRef: RefObject<HTMLDivElement | null>;
  canvasRef: RefObject<HTMLCanvasElement | null>;
  stars: ReadonlyArray<CosmosStar>;
  clusters: ReadonlyArray<CosmosCluster>;
  avoidAnchors: ReadonlyArray<CosmosAnchor>;
  selectedCluster: number | null;
  tuning: CosmosTuning;
};

export function useCosmosRunner({
  wrapRef,
  canvasRef,
  stars,
  clusters,
  avoidAnchors,
  selectedCluster,
  tuning,
}: UseCosmosRunnerArgs) {
  const perf = usePerfGates();
  const staticMode = perf.reduced || perf.light;
  const simRef = useRef<CosmosSimulation | null>(null);
  const stopRafRef = useRef<(() => void) | null>(null);
  const sizeRef = useRef({ width: 320, height: 268 });

  if (!simRef.current) simRef.current = new CosmosSimulation();

  const paintFrame = useCallback(
    (now: number) => {
      const canvas = canvasRef.current;
      const sim = simRef.current;
      if (!canvas || !sim) return;
      const ctx = canvas.getContext('2d');
      if (!ctx) return;
      sim.draw(ctx, now, staticMode);
    },
    [canvasRef, staticMode],
  );

  const wake = useCallback(() => {
    const sim = simRef.current;
    if (!sim) return;
    if (staticMode) {
      sim.snapToTargets();
      paintFrame(performance.now());
      return;
    }
    if (stopRafRef.current) return;
    let last = 0;
    const stop = startVisibleRaf(
      (now) => {
        const dt = last ? now - last : 16;
        last = now;
        const active = sim.step(dt);
        paintFrame(now);
        if (!active) {
          stop();
          if (stopRafRef.current === stop) stopRafRef.current = null;
        }
      },
      {
        onHide: () => {
          last = 0;
        },
      },
    );
    stopRafRef.current = stop;
  }, [paintFrame, staticMode]);

  useEffect(() => {
    return () => {
      stopRafRef.current?.();
      stopRafRef.current = null;
    };
  }, []);

  useEffect(() => {
    const wrap = wrapRef.current;
    const canvas = canvasRef.current;
    const sim = simRef.current;
    if (!wrap || !canvas || !sim) return;

    const resize = () => {
      const rect = wrap.getBoundingClientRect();
      const width = Math.max(200, Math.round(rect.width));
      const height = Math.max(200, Math.round(rect.height));
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      sizeRef.current = { width, height };
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
      const ctx = canvas.getContext('2d');
      ctx?.setTransform(dpr, 0, 0, dpr, 0, 0);
      sim.setSize(width, height);
      sim.refreshPalette();
      paintFrame(performance.now());
      wake();
    };

    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(wrap);

    const mo = new MutationObserver(() => {
      sim.refreshPalette();
      paintFrame(performance.now());
    });
    mo.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['data-scheme', 'style'],
    });

    return () => {
      ro.disconnect();
      mo.disconnect();
    };
  }, [canvasRef, paintFrame, wake, wrapRef]);

  useEffect(() => {
    simRef.current?.setStars(stars);
    wake();
  }, [stars, wake]);

  useEffect(() => {
    simRef.current?.setClusters(clusters, selectedCluster);
    wake();
  }, [clusters, selectedCluster, wake]);

  useEffect(() => {
    simRef.current?.setAvoidAnchors(avoidAnchors);
    wake();
  }, [avoidAnchors, wake]);

  useEffect(() => {
    simRef.current?.setTuning(tuning);
    wake();
  }, [tuning, wake]);

  return { simRef, sizeRef, wake };
}
