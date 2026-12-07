import { memo, useEffect, useRef } from 'react';
import { usePageVisible, useSlice } from '../../core';
import type { DeckSceneView } from '../../core/gen/rpc';
import { useReducedMotion } from '../../ui';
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
    a.cssA === b.cssA &&
    a.cssB === b.cssB &&
    a.motion.scrollSettleMs === b.motion.scrollSettleMs &&
    a.motion.longSide === b.motion.longSide
  );
}

export const DeckScene = memo(function DeckScene() {
  const ref = useRef<HTMLDivElement | null>(null);
  const scrollPauseRef = useRef(createScrollPause());
  const visible = usePageVisible();
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_deck', (s) => s, sameDeckScene);
  const settleMsRef = useRef(scene?.motion.scrollSettleMs ?? 110);
  settleMsRef.current = scene?.motion.scrollSettleMs ?? 110;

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
    if (scene?.cssA && scene?.cssB) {
      el.style.setProperty('--scene-a', scene.cssA);
      el.style.setProperty('--scene-b', scene.cssB);
    } else {
      el.style.removeProperty('--scene-a');
      el.style.removeProperty('--scene-b');
    }
  }, [scene?.cssA, scene?.cssB]);

  const colors = scene?.colors as SceneColors | null | undefined;
  const live = Boolean(scene?.live && !reduced && colors);
  const running = Boolean(live && scene?.animate && visible);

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
