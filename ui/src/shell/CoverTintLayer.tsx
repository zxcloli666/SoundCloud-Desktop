import { type CSSProperties, memo } from 'react';
import { useSlice } from '../core';
import { useReducedMotion } from '../ui';
import { type CoverTintView, sameCoverTint } from './backgroundComparators';

export const CoverTint = memo(function CoverTint() {
  const reduced = useReducedMotion();
  const tint = useSlice(
    'ui.scene_glow',
    (s): CoverTintView => ({
      enabled: s?.cover_tint ?? false,
      animate: s?.animate ?? true,
      a: s?.cover_a ?? null,
      b: s?.cover_b ?? null,
    }),
    sameCoverTint,
  );
  if (!tint.enabled) return null;

  const style = {
    ['--cover-a' as string]: tint.a ?? 'transparent',
    ['--cover-b' as string]: tint.b ?? tint.a ?? 'transparent',
    opacity: tint.a ? 1 : 0,
  } as CSSProperties;

  return (
    <div
      aria-hidden="true"
      className="sh-cover-tint"
      data-animate={tint.animate && !reduced ? '' : undefined}
      style={style}
    />
  );
});
