import { memo } from 'react';
import { useSlice } from '../core';
import { AudioLinesIcon } from '../ui';

export const BrandMark = memo(function BrandMark({ subtitle }: { subtitle: string }) {
  const perfMode = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const animate = perfMode !== 'light';

  return (
    <div className="au-brand">
      <div className={animate ? 'au-brand__wrap is-float' : 'au-brand__wrap'}>
        <div className="au-brand__glow" aria-hidden="true" />
        {animate &&
          [0, 1, 2].map((i) => (
            <span
              key={i}
              aria-hidden="true"
              className="au-anim au-brand__sonar"
              style={{ animationDelay: `${i}s` }}
            />
          ))}
        <div className="au-brand__tile">
          <AudioLinesIcon size={36} />
        </div>
      </div>
      <h1 className="au-brand__word">SoundCloud</h1>
      <p className="au-brand__sub">{subtitle}</p>
    </div>
  );
});
