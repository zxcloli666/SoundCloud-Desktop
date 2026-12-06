import { type CSSProperties, memo } from 'react';
import { useSlice } from '../core';
import { StarIcon } from '../ui';
import './AuthBackdrop.css';

type DotSeed = {
  i: number;
  size: number;
  left: number;
  top: number;
  delay: number;
  duration: number;
  min: number;
  max: number;
};

type StarSeed = DotSeed & { rot: number };

const DOT_SEEDS: DotSeed[] = Array.from({ length: 44 }, (_, i) => ({
  i,
  size: 2 + (i % 3),
  left: (i * 71) % 100,
  top: (i * 29) % 100,
  delay: (i * 0.31) % 4,
  duration: 3 + (i % 4),
  min: 0.17 + (i % 3) * 0.085,
  max: 0.47 + (i % 3) * 0.1,
}));

const STAR_SEEDS: StarSeed[] = Array.from({ length: 46 }, (_, i) => {
  const k = i + 7;
  return {
    i,
    size: 6 + ((k * 7) % 14),
    left: (k * 37) % 100,
    top: (k * 53) % 100,
    rot: (k * 41) % 360,
    delay: (k * 0.27) % 5,
    duration: 4 + (k % 5),
    min: 0.15 + (k % 4) * 0.05,
    max: 0.47 + (k % 4) * 0.1,
  };
});

const ORB_COLORS = [
  'var(--color-accent)',
  'var(--color-accent-hover)',
  'rgb(var(--ink) / 0.55)',
] as const;

export const AuthBackdrop = memo(function AuthBackdrop() {
  const perfMode = useSlice('themes.look', (l) => l?.perfMode ?? 'beauty');

  if (perfMode === 'light') {
    return (
      <div className="au-backdrop" aria-hidden="true">
        <div className="au-orb--flat" />
      </div>
    );
  }

  const ratio = perfMode === 'medium' ? 0.5 : 1;
  const dots = DOT_SEEDS.slice(0, Math.round(DOT_SEEDS.length * ratio));
  const stars = STAR_SEEDS.slice(0, Math.round(STAR_SEEDS.length * ratio));

  return (
    <>
      <div className="au-backdrop" aria-hidden="true">
        <div className="au-orb au-orb--a" />
        <div className="au-orb au-orb--b" />
        <div className="au-orb au-orb--c" />
      </div>
      <div className="au-backdrop" aria-hidden="true">
        {dots.map((d) => (
          <div
            key={`d-${d.i}`}
            className="au-star-dot"
            style={
              {
                width: d.size,
                height: d.size,
                left: `${d.left}%`,
                top: `${d.top}%`,
                background: ORB_COLORS[d.i % 3],
                '--au-min': d.min,
                '--au-max': d.max,
                '--au-dur': `${d.duration}s`,
                '--au-del': `${d.delay}s`,
              } as CSSProperties
            }
          />
        ))}
        {stars.map((s) => (
          <div
            key={`s-${s.i}`}
            className="au-star-shape"
            style={
              {
                left: `${s.left}%`,
                top: `${s.top}%`,
                color: ORB_COLORS[s.i % 3],
                transform: `rotate(${s.rot}deg)`,
                '--au-min': s.min,
                '--au-max': s.max,
                '--au-dur': `${s.duration}s`,
                '--au-del': `${s.delay}s`,
              } as CSSProperties
            }
          >
            <StarIcon size={s.size} filled />
          </div>
        ))}
      </div>
    </>
  );
});
