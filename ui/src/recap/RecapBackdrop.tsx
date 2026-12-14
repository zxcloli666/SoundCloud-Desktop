import { type CSSProperties, memo, useEffect, useRef } from 'react';
import { usePageVisible } from '../core';
import type { DeckSceneMotion } from '../core/gen/rpc';
import {
  type AmbientMatter,
  createAmbientMatter,
  type SceneColors,
  stillReaction,
} from '../home/scene/ambientMatter';
import { usePerfGates } from '../ui';
import type { RecapPalette } from './palettes';

const RECAP_MOTION: DeckSceneMotion = {
  longSide: 280,
  frameMs: 33,
  maxStepMs: 100,
  blendMs: 320,
  accentGapMs: 400,
  scrollSettleMs: 180,
  speedsUp: [0.22, 0.22, 0.22, 0.22],
  speedsDown: [0.18, 0.18, 0.18, 0.18],
  bassBins: 8,
  bassGain: 1,
  energyGain: 1,
  pulseGain: 1,
  accentBassMin: 0.4,
  accentPulseMin: 0.4,
  accentKickBase: 0.2,
  accentKickPulse: 0.4,
  contourAttackMs: 180,
  contourDecayMs: 420,
  phaseBase: 0.22,
  phaseBlend: 0.2,
  scaleBassFloor: 0.25,
  scaleEnergy: 0.06,
  scaleBass: 0.08,
  scalePulse: 0.06,
  contourBase: 0.44,
  contourIdleGain: 0.08,
  contourLiveGain: 0.16,
  contourEnergy: 0.35,
  contourBass: 0.45,
  contourPulse: 0.2,
  contourFloor: 0.18,
  contourSpan: 0.65,
};

function lerpColors(cur: SceneColors, dst: SceneColors, k: number): SceneColors {
  return [
    [
      cur[0][0] + (dst[0][0] - cur[0][0]) * k,
      cur[0][1] + (dst[0][1] - cur[0][1]) * k,
      cur[0][2] + (dst[0][2] - cur[0][2]) * k,
    ],
    [
      cur[1][0] + (dst[1][0] - cur[1][0]) * k,
      cur[1][1] + (dst[1][1] - cur[1][1]) * k,
      cur[1][2] + (dst[1][2] - cur[1][2]) * k,
    ],
    [
      cur[2][0] + (dst[2][0] - cur[2][0]) * k,
      cur[2][1] + (dst[2][1] - cur[2][1]) * k,
      cur[2][2] + (dst[2][2] - cur[2][2]) * k,
    ],
    [
      cur[3][0] + (dst[3][0] - cur[3][0]) * k,
      cur[3][1] + (dst[3][1] - cur[3][1]) * k,
      cur[3][2] + (dst[3][2] - cur[3][2]) * k,
    ],
  ];
}

export const RecapBackdrop = memo(function RecapBackdrop({
  palette,
  animate,
}: {
  palette: RecapPalette;
  animate: boolean;
}) {
  const visible = usePageVisible();
  const gates = usePerfGates();
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const rendererRef = useRef<AmbientMatter | null>(null);
  const targetRef = useRef<SceneColors>(palette.scene);
  const currentRef = useRef<SceneColors>(palette.scene);
  const phaseRef = useRef(0);
  targetRef.current = palette.scene;

  const canWebgl = !gates.reduced;
  const shouldRun = canWebgl && visible && animate;

  useEffect(() => {
    if (!canWebgl) return;
    const canvas = canvasRef.current;
    const host = canvas?.parentElement;
    if (!canvas || !host) return;

    const resize = (w: number, h: number) => {
      if (!w || !h) return;
      const scale = Math.min(1, RECAP_MOTION.longSide / Math.max(w, h));
      canvas.width = Math.max(1, Math.round(w * scale));
      canvas.height = Math.max(1, Math.round(h * scale));
      rendererRef.current?.draw(phaseRef.current, stillReaction, 0.25, 0.92);
    };

    const boot = () => {
      rendererRef.current = createAmbientMatter(canvas, RECAP_MOTION);
      rendererRef.current?.setColors(currentRef.current);
      resize(host.clientWidth, host.clientHeight);
    };

    const onLost = (e: Event) => {
      e.preventDefault();
      rendererRef.current = null;
    };

    boot();
    const ro = new ResizeObserver(([entry]) => {
      if (entry) resize(entry.contentRect.width, entry.contentRect.height);
    });
    ro.observe(host);
    canvas.addEventListener('webglcontextlost', onLost);
    canvas.addEventListener('webglcontextrestored', boot);

    return () => {
      ro.disconnect();
      canvas.removeEventListener('webglcontextlost', onLost);
      canvas.removeEventListener('webglcontextrestored', boot);
      rendererRef.current?.destroy();
      rendererRef.current = null;
    };
  }, [canWebgl]);

  useEffect(() => {
    if (!shouldRun) {
      currentRef.current = targetRef.current;
      rendererRef.current?.setColors(currentRef.current);
      rendererRef.current?.draw(phaseRef.current, stillReaction, 0.25, 0.92);
      return;
    }
    let raf = 0;
    let last = performance.now();
    const minStep = RECAP_MOTION.frameMs;

    const frame = (now: number) => {
      raf = requestAnimationFrame(frame);
      const dt = now - last;
      if (dt < minStep) return;
      last = now;
      const sec = Math.min(0.1, dt / 1000);
      phaseRef.current += sec * RECAP_MOTION.phaseBase;
      currentRef.current = lerpColors(
        currentRef.current,
        targetRef.current,
        Math.min(1, sec * 3.5),
      );
      rendererRef.current?.setColors(currentRef.current);
      rendererRef.current?.draw(phaseRef.current, stillReaction, 0.28, 0.94);
    };

    raf = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(raf);
  }, [shouldRun]);

  const style = {
    ['--rc-accent' as string]: palette.accent,
    ['--rc-secondary' as string]: palette.secondary,
  } as CSSProperties;

  return (
    <div className="rc-backdrop" style={style} aria-hidden="true">
      {canWebgl && <canvas ref={canvasRef} className="rc-backdrop__canvas" />}
      <div className="rc-backdrop__wash" />
      <div className="rc-backdrop__grain" />
    </div>
  );
});
