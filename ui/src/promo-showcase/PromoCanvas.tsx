import { memo, useEffect, useRef, useState } from 'react';
import { usePageVisible } from '../core';
import { usePerfGates } from '../ui';
import { mountEffectEngine } from './effects/engine';
import type { PointerField, PromoEffectConfig } from './types';

function readIsLightScheme(): boolean {
  if (typeof document === 'undefined') return false;
  return document.documentElement.getAttribute('data-scheme') === 'white';
}

export const PromoCanvas = memo(function PromoCanvas({
  effect,
  pointerRef,
}: {
  effect: PromoEffectConfig;
  pointerRef: { current: PointerField };
}) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const visible = usePageVisible();
  const perf = usePerfGates();
  const [isLight, setIsLight] = useState(readIsLightScheme);
  const { kind, density, speed, wind, tint } = effect;

  useEffect(() => {
    if (typeof MutationObserver === 'undefined' || typeof document === 'undefined') return;
    const root = document.documentElement;
    const update = () => setIsLight(readIsLightScheme());
    update();
    const obs = new MutationObserver(update);
    obs.observe(root, { attributes: true, attributeFilter: ['data-scheme'] });
    return () => obs.disconnect();
  }, []);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || kind === 'none') return;
    const animate = visible && perf.canvasAllowed;
    const quality = perf.perfMode === 'medium' ? 0.65 : perf.light ? 0.45 : 1;
    return mountEffectEngine({
      canvas,
      config: { kind, density, speed, wind, tint },
      pointerRef,
      animate,
      isLight,
      quality,
    });
  }, [
    kind,
    density,
    speed,
    wind,
    tint,
    visible,
    perf.canvasAllowed,
    perf.perfMode,
    perf.light,
    isLight,
    pointerRef,
  ]);

  if (kind === 'none') return null;

  return <canvas ref={canvasRef} className="ps-canvas" aria-hidden="true" />;
});
