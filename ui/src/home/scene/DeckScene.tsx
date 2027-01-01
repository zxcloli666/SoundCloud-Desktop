import { memo, useEffect, useRef } from 'react';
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
}: {
  paused?: boolean;
  pauseForMobilePlayer?: boolean;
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

  const colors = scene?.colors as SceneColors | null | undefined;
  const live = Boolean(scene?.live && canvasAllowed && colors);
  const running = Boolean(
    live && scene?.animate && visible && !paused && !(pauseForMobilePlayer && mobilePlayerOpen),
  );

  return (
    <div
      ref={ref}
      aria-hidden="true"
      data-ui="deck-scene"
      data-live={live ? 'true' : 'false'}
      className="deck-scene"
    >
      {live && colors && scene && (
        <SceneCanvas
          colors={colors}
          motion={scene.motion}
          running={running}
          scrollPause={scrollPauseRef.current}
        />
      )}
      <div className="deck-scene-wash" />
    </div>
  );
});
