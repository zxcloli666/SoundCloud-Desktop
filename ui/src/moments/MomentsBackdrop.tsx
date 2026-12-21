import { type CSSProperties, memo } from 'react';
import { usePageVisible, useSlice } from '../core';
import type { MomentsSceneView } from '../core/gen/rpc';
import { imageProxyUrl, SafeImg, usePerfGates } from '../ui';
import './MomentsBackdrop.css';

function sameMomentsScene(
  a: MomentsSceneView | undefined,
  b: MomentsSceneView | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.live === b.live &&
    a.animate === b.animate &&
    a.cover_raw === b.cover_raw &&
    a.primary === b.primary &&
    a.secondary === b.secondary
  );
}

export const MomentsBackdrop = memo(function MomentsBackdrop() {
  const gates = usePerfGates();
  const visible = usePageVisible();
  const scene = useSlice('ui.scene_moments', (s) => s, sameMomentsScene);
  const art = imageProxyUrl(scene?.cover_raw ?? null, 't500x500');
  const blurPx = gates.blur(64);
  const style = {
    ['--mo-tint-a' as string]: scene?.primary ?? 'var(--color-accent)',
    ['--mo-tint-b' as string]: scene?.secondary ?? 'rgb(var(--info))',
  } as CSSProperties;

  if (!scene?.live || gates.reduced) {
    return (
      <div data-ui="moments-backdrop" className="mo-bg is-flat" style={style} aria-hidden="true" />
    );
  }

  return (
    <div
      data-ui="moments-backdrop"
      data-paused={!visible || !scene.animate ? '1' : undefined}
      className="mo-bg"
      style={style}
      aria-hidden="true"
    >
      {art && blurPx > 0 && (
        <SafeImg
          key={art}
          src={art}
          alt=""
          decoding="async"
          draggable={false}
          className="mo-bg__art"
          style={{ filter: `blur(${blurPx}px) saturate(1.25)` }}
        />
      )}
      <div className="mo-bg__orb mo-bg__orb--a" />
      <div className="mo-bg__orb mo-bg__orb--b" />
      <div className="mo-bg__orb mo-bg__orb--c" />
      <div className="mo-bg__veil" />
    </div>
  );
});
