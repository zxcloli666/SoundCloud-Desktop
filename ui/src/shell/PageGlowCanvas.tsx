import { type CSSProperties, memo } from 'react';
import { useSlice } from '../core';
import type { GlowSceneView } from '../core/gen/rpc';
import { StarIcon } from '../ui';
import { type PageGlowData, type StarPerf, sameStarPerf } from './backgroundComparators';

const PAGE_STAR_SEEDS = Array.from({ length: 46 }, (_, i) => {
  const k = i + 7;
  return {
    i,
    size: 6 + ((k * 7) % 14),
    left: (k * 37) % 100,
    top: (k * 53) % 100,
    rot: (k * 41) % 360,
    delay: (k * 0.27) % 5,
    duration: 4 + (k % 5),
    min: (0.18 + (k % 4) * 0.06) * 0.7,
    max: (0.55 + (k % 4) * 0.12) * 0.7,
  };
});

const PAGE_DOT_SEEDS = Array.from({ length: 44 }, (_, i) => ({
  i,
  size: 2 + (i % 3),
  left: (i * 71) % 100,
  top: (i * 29) % 100,
  delay: (i * 0.31) % 4,
  duration: 3 + (i % 4),
  min: (0.2 + (i % 3) * 0.1) * 0.7,
  max: (0.55 + (i % 3) * 0.12) * 0.7,
}));

const PageStarField = memo(function PageStarField({
  orbs,
  reduced,
}: {
  orbs: readonly string[];
  reduced: boolean;
}) {
  const perf = useSlice(
    'ui.perf',
    (p): StarPerf => ({
      light: p?.light ?? false,
      ratio: p?.auth_star_ratio ?? 1,
    }),
    sameStarPerf,
  );
  if (perf.light || perf.ratio <= 0 || orbs.length === 0) return null;

  const dotCount = Math.ceil(PAGE_DOT_SEEDS.length * perf.ratio);
  const starCount = Math.ceil(PAGE_STAR_SEEDS.length * perf.ratio);
  const dots = PAGE_DOT_SEEDS.slice(0, dotCount);
  const stars = PAGE_STAR_SEEDS.slice(0, starCount);
  const animate = !reduced;

  return (
    <div className="sh-stars" aria-hidden="true">
      {dots.map((d) => {
        const color = orbs[d.i % orbs.length];
        return (
          <div
            key={`d-${d.i}`}
            className={animate ? 'sh-star-dot sh-star-twinkle' : 'sh-star-dot'}
            style={
              {
                width: `${d.size}px`,
                height: `${d.size}px`,
                left: `${d.left}%`,
                top: `${d.top}%`,
                background: color,
                opacity: animate ? undefined : d.max,
                ['--min' as string]: d.min,
                ['--max' as string]: d.max,
                ['--st-dur' as string]: `${d.duration}s`,
                ['--st-del' as string]: `${d.delay}s`,
              } as CSSProperties
            }
          />
        );
      })}
      {stars.map((s) => {
        const color = orbs[s.i % orbs.length];
        return (
          <div
            key={`s-${s.i}`}
            className={animate ? 'sh-star-glyph sh-star-twinkle' : 'sh-star-glyph'}
            style={
              {
                left: `${s.left}%`,
                top: `${s.top}%`,
                color,
                opacity: animate ? undefined : s.max,
                transform: `rotate(${s.rot}deg)`,
                ['--min' as string]: s.min,
                ['--max' as string]: s.max,
                ['--st-dur' as string]: `${s.duration}s`,
                ['--st-del' as string]: `${s.delay}s`,
              } as CSSProperties
            }
          >
            <StarIcon size={s.size} filled />
          </div>
        );
      })}
    </div>
  );
});

export const PageGlowCanvas = memo(function PageGlowCanvas({
  scene,
  reduced,
  data,
}: {
  scene: GlowSceneView | undefined;
  reduced: boolean;
  data: PageGlowData;
}) {
  const calmLive = scene?.live ?? true;
  const effectiveLevel = data.level === 'calm' && !calmLive ? 'off' : data.level;
  const animate = (scene?.animate ?? true) && !reduced && !data.noMotion;
  const drift = (scene?.drift ?? true) && !reduced && !data.noMotion;

  const list = data.colors && data.colors.length > 0 ? data.colors : null;
  const a = list ? list[0] : (scene?.a ?? 'var(--color-accent)');
  const b = list ? list[1 % list.length] : (scene?.b ?? 'var(--color-accent)');
  const c = list ? list[2 % list.length] : (scene?.c ?? 'var(--color-accent-hover)');

  const style = {
    ['--glow-a' as string]: a,
    ['--glow-b' as string]: b,
    ['--glow-c' as string]: c,
  } as CSSProperties;

  return (
    <div
      data-ui="page-glow"
      data-level={effectiveLevel}
      data-animate={animate ? '' : undefined}
      data-drift={drift ? '' : undefined}
      style={style}
      aria-hidden="true"
    >
      <div className="glow-orb glow-orb-a" />
      <div className="glow-orb glow-orb-b" />
      <div className="glow-orb glow-orb-c" />
      {data.stars && <PageStarField orbs={data.stars} reduced={reduced} />}
    </div>
  );
});
