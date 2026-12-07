import { memo, useEffect, useRef } from 'react';
import { usePerfGates } from '../ui';
import { paintEffectStill, watchEffectFrames } from './effectClock';
import { drawEffectScene, type EffectFrame, type EffectVisualScene } from './effectScene';

const MAX_DPR = 2;

export const EffectCanvas = memo(function EffectCanvas({
  scene,
  className,
}: {
  scene: EffectVisualScene;
  className?: string;
}) {
  const ref = useRef<HTMLCanvasElement | null>(null);
  const sceneRef = useRef(scene);
  sceneRef.current = scene;
  const gates = usePerfGates();
  const animated = gates.canvasAllowed;

  useEffect(() => {
    const canvas = ref.current;
    const ctx = canvas?.getContext('2d');
    if (!canvas || !ctx) return;

    let width = 0;
    let height = 0;
    let stopWatch: (() => void) | null = null;
    let inView = true;

    const paint = (frame: EffectFrame) => {
      if (width <= 0 || height <= 0) return;
      drawEffectScene(ctx, width, height, frame, sceneRef.current);
    };

    const syncWatch = () => {
      if (animated && inView && width > 0 && height > 0) {
        if (!stopWatch) stopWatch = watchEffectFrames(paint);
      } else if (stopWatch) {
        stopWatch();
        stopWatch = null;
      }
    };

    const resize = () => {
      const dpr = Math.min(MAX_DPR, window.devicePixelRatio || 1);
      width = canvas.clientWidth;
      height = canvas.clientHeight;
      if (width <= 0 || height <= 0) {
        syncWatch();
        return;
      }
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      paintEffectStill(paint);
      syncWatch();
    };

    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(canvas);
    const io = new IntersectionObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      inView = entry.isIntersecting;
      syncWatch();
    });
    io.observe(canvas);

    return () => {
      ro.disconnect();
      io.disconnect();
      if (stopWatch) {
        stopWatch();
        stopWatch = null;
      }
    };
  }, [animated]);

  useEffect(() => {
    if (animated) return;
    const canvas = ref.current;
    const ctx = canvas?.getContext('2d');
    if (!canvas || !ctx || canvas.clientWidth <= 0 || canvas.clientHeight <= 0) return;
    paintEffectStill((frame) =>
      drawEffectScene(ctx, canvas.clientWidth, canvas.clientHeight, frame, scene),
    );
  }, [scene, animated]);

  return <canvas ref={ref} aria-hidden="true" className={className} />;
});
