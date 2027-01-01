import { memo } from 'react';
import { useSlice } from '../core';
import type { AmbientSceneView } from '../core/gen/rpc';
import { imageProxyUrl, useReducedMotion } from '../ui';

function sameAmbient(a: AmbientSceneView | undefined, b: AmbientSceneView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.live === b.live && (!a.live || a.cover_raw === b.cover_raw);
}

export const NowPlayingGlow = memo(function NowPlayingGlow() {
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_ambient', (s) => s, sameAmbient);
  const cover = scene?.live && !reduced ? imageProxyUrl(scene.cover_raw, 't200x200') : null;
  if (!cover) return null;
  return (
    <div className="npb-bg-glow" style={{ backgroundImage: `url(${cover})` }} aria-hidden="true" />
  );
});
