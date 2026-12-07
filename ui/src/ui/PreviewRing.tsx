import { memo } from 'react';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import './PreviewRing.css';

const PreviewRingInner = memo(function PreviewRingInner({
  urn,
  radius = 8,
  className,
}: {
  urn: string;
  radius?: number;
  className?: string;
}) {
  const active = useSlice(
    'player.preview',
    (p) => p?.phase === 'playing' && p.kind === 'hover' && p.urn === urn,
  );
  if (!active) return null;

  return (
    <svg
      data-ui="preview-ring"
      className={className ? `ui-prev-ring ${className}` : 'ui-prev-ring'}
      viewBox="0 0 100 100"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <rect
        x="1.5"
        y="1.5"
        width="97"
        height="97"
        rx={radius}
        fill="none"
        stroke="var(--color-accent)"
        strokeWidth="3"
        pathLength={1000}
        strokeDasharray={1000}
      />
    </svg>
  );
});

export const PreviewRing = memo(function PreviewRing({
  urn,
  radius = 8,
  className,
}: {
  urn: string;
  radius?: number;
  className?: string;
}) {
  return (
    <ProfileScope id="preview-ring">
      <PreviewRingInner urn={urn} radius={radius} className={className} />
    </ProfileScope>
  );
});
