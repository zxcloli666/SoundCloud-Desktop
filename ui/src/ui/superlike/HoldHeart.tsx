import type React from 'react';
import { memo } from 'react';
import type { MessageKey } from '../../i18n';
import { usePerfGates } from '../motion';
import { HeartIcon } from '../PlayerIcons';
import { SuperHeart } from './SuperHeart';
import { type HeartGesture, RING_FILL_MS } from './useHeartGesture';
import './superlike.css';

const SPARKS = [0, 45, 90, 135, 180, 225, 270, 315];
const SPARK_COLORS = [
  'var(--color-superlike-from)',
  'var(--color-superlike-via)',
  'var(--color-superlike-to)',
];

type Translate = (key: MessageKey, vars?: Record<string, string | number>) => string;

export function heartLabel(t: Translate, liked: boolean, superliked: boolean): string {
  if (superliked) return t('libSuperSuperliked');
  return liked ? t('unlike') : t('like');
}

export function heartTitle(t: Translate, liked: boolean, superliked: boolean): string {
  const hint = superliked ? t('libSuperHoldToRemove') : t('libSuperHoldHint');
  return `${heartLabel(t, liked, superliked)} · ${hint}`;
}

export function HeartGlyph({
  liked,
  superliked,
  size,
}: {
  liked: boolean;
  superliked: boolean;
  size: number;
}) {
  if (superliked) return <SuperHeart size={size} />;
  return <HeartIcon size={size} filled={liked} />;
}

export const HoldHeart = memo(function HoldHeart({
  liked,
  superliked,
  size,
  gesture,
}: {
  liked: boolean;
  superliked: boolean;
  size: number;
  gesture: HeartGesture;
}) {
  return (
    <span className="superlike-anchor" style={{ width: size, height: size }}>
      <span
        key={gesture.burst}
        className={gesture.bursting ? 'superlike-anchor superlike-pop' : 'superlike-anchor'}
      >
        <HeartGlyph liked={liked} superliked={superliked} size={size} />
      </span>
      {gesture.holding && <HoldRing />}
      {gesture.bursting && <Burst key={gesture.burst} size={size} />}
    </span>
  );
});

function HoldRing() {
  return (
    <svg
      className="superlike-ring"
      viewBox="0 0 36 36"
      aria-hidden="true"
      style={{ '--superlike-hold': `${RING_FILL_MS}ms` } as React.CSSProperties}
    >
      <circle className="superlike-ring-track" cx="18" cy="18" r="16" />
      <circle className="superlike-ring-fill" cx="18" cy="18" r="16" pathLength={100} />
    </svg>
  );
}

function Burst({ size }: { size: number }) {
  const perf = usePerfGates();
  if (perf.light || perf.reduced) return null;
  const count = perf.perfMode === 'beauty' ? SPARKS.length : 4;
  const sparks = SPARKS.slice(0, count);
  return (
    <>
      <span className="superlike-wave" />
      {sparks.map((angle, i) => (
        <span
          key={angle}
          className="superlike-spark"
          style={
            {
              '--superlike-angle': `${angle}deg`,
              '--superlike-reach': `${-Math.round(size * 1.35)}px`,
              '--superlike-spark-color': SPARK_COLORS[i % SPARK_COLORS.length],
            } as React.CSSProperties
          }
        />
      ))}
    </>
  );
}
