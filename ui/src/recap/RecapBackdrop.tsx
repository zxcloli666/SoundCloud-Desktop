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
  long_side: 280,
  frame_ms: 33,
  max_step_ms: 100,
  blend_ms: 320,
  accent_gap_ms: 400,
  scroll_settle_ms: 180,
  speeds_up: [0.22, 0.22, 0.22, 0.22],
  speeds_down: [0.18, 0.18, 0.18, 0.18],
  bass_bins: 8,
  bass_gain: 1,
  energy_gain: 1,
  pulse_gain: 1,
  accent_bass_min: 0.4,
  accent_pulse_min: 0.4,
  accent_kick_base: 0.2,
  accent_kick_pulse: 0.4,
  contour_attack_ms: 180,
  contour_decay_ms: 420,
  phase_base: 0.22,
  phase_blend: 0.2,
  scale_bass_floor: 0.25,
  scale_energy: 0.06,
  scale_bass: 0.08,
  scale_pulse: 0.06,
  contour_base: 0.44,
  contour_idle_gain: 0.08,
  contour_live_gain: 0.16,
  contour_energy: 0.35,
  contour_bass: 0.45,
  contour_pulse: 0.2,
  contour_floor: 0.18,
  contour_span: 0.65,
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
      const scale = Math.min(1, RECAP_MOTION.long_side / Math.max(w, h));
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
    const minStep = RECAP_MOTION.frame_ms;

    const frame = (now: number) => {
      raf = requestAnimationFrame(frame);
      const dt = now - last;
      if (dt < minStep) return;
      last = now;
      const sec = Math.min(0.1, dt / 1000);
      phaseRef.current += sec * RECAP_MOTION.phase_base;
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
