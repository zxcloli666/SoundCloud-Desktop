import { memo, useEffect, useMemo, useRef } from 'react';
import { usePageVisible, useSlice } from '../../core';
import type { DeckSceneView } from '../../core/gen/rpc';
import { useMobilePlayerOpen } from '../../player/mobilePlayerOpen';
import { usePerfGates } from '../../ui';
import type { SceneColors } from './ambientMatter';
import { SceneCanvas } from './SceneCanvas';
import { createScrollPause } from './sceneLoop';

function sameDeckScene(a: DeckSceneView | undefined, b: DeckSceneView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.live === b.live &&
    a.animate === b.animate &&
    a.key === b.key &&
    a.css_a === b.css_a &&
    a.css_b === b.css_b &&
    a.motion.scroll_settle_ms === b.motion.scroll_settle_ms &&
    a.motion.long_side === b.motion.long_side
  );
}

export const DeckScene = memo(function DeckScene({
  paused = false,
  pauseForMobilePlayer = false,
  canvas = true,
  maxLongSide,
  minFrameMs,
}: {
  paused?: boolean;
  pauseForMobilePlayer?: boolean;
  /** Render only the CSS scene wash (no WebGL context). */
  canvas?: boolean;
  maxLongSide?: number;
  minFrameMs?: number;
}) {
  const ref = useRef<HTMLDivElement | null>(null);
  const scrollPauseRef = useRef(createScrollPause());
  const visible = usePageVisible();
  const mobilePlayerOpen = useMobilePlayerOpen();
  const { canvasAllowed } = usePerfGates();
  const scene = useSlice('ui.scene_deck', (s) => s, sameDeckScene);
  const settleMsRef = useRef(scene?.motion.scroll_settle_ms ?? 110);
  settleMsRef.current = scene?.motion.scroll_settle_ms ?? 110;

  useEffect(() => {
    const root = ref.current?.closest<HTMLElement>('[data-ui="main"]');
    if (!root) return;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const ctrl = scrollPauseRef.current;
    const onScroll = () => {
      ctrl.setPaused(true);
      if (timer !== null) clearTimeout(timer);
      timer = setTimeout(() => ctrl.setPaused(false), settleMsRef.current);
    };
    root.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      root.removeEventListener('scroll', onScroll);
      if (timer !== null) clearTimeout(timer);
      ctrl.setPaused(false);
    };
  }, []);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    if (scene?.css_a && scene?.css_b) {
      el.style.setProperty('--scene-a', scene.css_a);
      el.style.setProperty('--scene-b', scene.css_b);
    } else {
      el.style.removeProperty('--scene-a');
      el.style.removeProperty('--scene-b');
    }
  }, [scene?.css_a, scene?.css_b]);

  const sceneMotion = useMemo(() => {
    const motion = scene?.motion;
    if (!motion || (maxLongSide == null && minFrameMs == null)) return motion;
    return {
      ...motion,
      long_side: maxLongSide == null ? motion.long_side : Math.min(motion.long_side, maxLongSide),
      frame_ms: minFrameMs == null ? motion.frame_ms : Math.max(motion.frame_ms, minFrameMs),
    };
  }, [scene?.motion, maxLongSide, minFrameMs]);
  const colors = scene?.colors as SceneColors | null | undefined;
  const live = Boolean(scene?.live && canvasAllowed && colors);
  const washLive = canvas ? live : Boolean(scene?.live && colors);
  const running = Boolean(
    canvas &&
      live &&
      scene?.animate &&
      visible &&
      !paused &&
      !(pauseForMobilePlayer && mobilePlayerOpen),
  );

  return (
    <div
      ref={ref}
      aria-hidden="true"
      data-ui="deck-scene"
      data-live={washLive ? 'true' : 'false'}
      className="deck-scene"
    >
      {canvas && live && colors && scene && sceneMotion && (
        <SceneCanvas
          colors={colors}
          motion={sceneMotion}
          running={running}
          scrollPause={scrollPauseRef.current}
        />
      )}
      <div className="deck-scene-wash" />
    </div>
  );
});
