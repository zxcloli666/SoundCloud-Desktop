import { memo } from 'react';
import { useSlice } from '../core';
import { StarIcon } from '../ui';
import './star-badge.css';

type TierLook = {
  background: string;
  ring: string;
  glow: string;
  starColor: string;
  pips: number;
  sheen: boolean;
  sparkles: boolean;
};

const NIGHT_STARS =
  'radial-gradient(1px 1px at 18% 30%, #fff 60%, transparent 61%), radial-gradient(1px 1px at 46% 72%, #e0f2fe 60%, transparent 61%), radial-gradient(1.5px 1.5px at 74% 26%, #fff 60%, transparent 61%), radial-gradient(1px 1px at 90% 70%, #bae6fd 60%, transparent 61%)';

const LOOKS: Record<number, TierLook> = {
  0: {
    background: 'linear-gradient(135deg, #5b21b6, #7c3aed 55%, #a855f7)',
    ring: '196,181,253',
    glow: '139,92,246',
    starColor: '#fbbf24',
    pips: 0,
    sheen: false,
    sparkles: false,
  },
  1: {
    background: 'linear-gradient(135deg, #9d174d, #db2777 50%, #f472b6)',
    ring: '251,207,232',
    glow: '236,72,153',
    starColor: '#fde68a',
    pips: 1,
    sheen: true,
    sparkles: false,
  },
  2: {
    background: 'linear-gradient(120deg, #991b1b, #ea580c 45%, #f59e0b 80%, #fcd34d)',
    ring: '254,215,170',
    glow: '249,115,22',
    starColor: '#fffbeb',
    pips: 2,
    sheen: true,
    sparkles: false,
  },
  3: {
    background: `${NIGHT_STARS}, linear-gradient(110deg, #0f172a, #312e81 40%, #1d4ed8 75%, #0891b2)`,
    ring: '165,243,252',
    glow: '56,189,248',
    starColor: '#fde047',
    pips: 3,
    sheen: true,
    sparkles: true,
  },
};

const SPARKLES = [
  { left: '-3px', top: '-3px', delay: '0s' },
  { left: '82%', top: '-4px', delay: '0.7s' },
  { left: '38%', top: '88%', delay: '1.3s' },
];

export const StarBadge = memo(function StarBadge({
  size = 'sm',
  tier = 0,
}: {
  size?: 'sm' | 'lg';
  tier?: number;
}) {
  const perf = useSlice('settings.desktop', (s) => s?.perf_mode ?? 'beauty');
  const clamped = Math.min(3, Math.max(0, tier));
  const look = LOOKS[clamped] ?? LOOKS[0];
  if (!look) return null;
  const isLg = size === 'lg';
  const glowPx = isLg ? 20 + clamped * 8 : 8 + clamped * 4;
  const moving = perf === 'beauty';
  const glow = perf !== 'light';

  return (
    <span className="sp-badge-wrap" data-tier={clamped}>
      <span
        className={`sp-badge ${isLg ? 'sp-badge--lg' : 'sp-badge--sm'} ${moving && look.sheen ? 'star-badge-sheen' : ''}`}
        style={{
          background: look.background,
          boxShadow: `inset 0 1px 0 rgba(255,255,255,0.28), 0 0 0 1px rgba(${look.ring},0.55), 0 1px 4px rgba(0,0,0,0.35)${
            glow || clamped > 0
              ? `, 0 0 ${glowPx}px rgba(${look.glow},${0.3 + clamped * 0.12})`
              : ''
          }`,
        }}
      >
        <span
          className="sp-badge__star"
          style={{
            color: look.starColor,
            filter: `drop-shadow(0 0 ${3 + clamped * 2}px rgba(${look.glow},0.8))`,
          }}
        >
          <StarIcon size={isLg ? 12 : 10} filled />
        </span>
        STAR
        {look.pips > 0 && (
          <span aria-hidden="true" className="sp-badge__pips">
            {Array.from({ length: look.pips }, (_, i) => {
              const edge = isLg ? 4 : 3;
              return (
                <span
                  key={i}
                  className="sp-badge__pip"
                  style={{
                    width: edge,
                    height: edge,
                    background: look.starColor,
                    boxShadow: `0 0 ${edge + 1}px ${look.starColor}`,
                  }}
                />
              );
            })}
          </span>
        )}
      </span>
      {moving && look.sparkles && glow && (
        <span aria-hidden="true" className="sp-badge__sparkles">
          {SPARKLES.map((s) => {
            const edge = isLg ? 7 : 5;
            return (
              <span
                key={s.left}
                className="star-badge-twinkle sp-badge__sparkle"
                style={{
                  left: s.left,
                  top: s.top,
                  width: edge,
                  height: edge,
                  animationDelay: s.delay,
                }}
              />
            );
          })}
        </span>
      )}
    </span>
  );
});
