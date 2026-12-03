import { memo } from 'react';
import { useSlice } from '../core';
import type { VideoHost } from '../core/gen/rpc';
import { useT } from '../i18n';
import { FilmIcon } from './Icons';
import './VideoSlot.css';

const SIZE = 34;
const STROKE = 2;
const R = (SIZE - STROKE) / 2;
const C = 2 * Math.PI * R;
const ARC = C * 0.28;

export type VideoLoadMarkProps = {
  host: VideoHost;
  className?: string;
};

export const VideoLoadMark = memo(function VideoLoadMark({ host, className }: VideoLoadMarkProps) {
  const t = useT();
  const on = useSlice('video.now', (v) => Boolean(v && v.host === host && v.curtain.loading));

  return (
    <span
      role="progressbar"
      data-ui="video-load"
      aria-hidden={!on}
      aria-label={t('videoLoading')}
      className={
        on
          ? `ui-vload is-on${className ? ` ${className}` : ''}`
          : `ui-vload${className ? ` ${className}` : ''}`
      }
    >
      {on && (
        <svg
          width={SIZE}
          height={SIZE}
          viewBox={`0 0 ${SIZE} ${SIZE}`}
          className="ui-vload__ring"
          aria-hidden="true"
        >
          <circle
            cx={SIZE / 2}
            cy={SIZE / 2}
            r={R}
            fill="none"
            stroke="rgb(255 255 255 / 0.16)"
            strokeWidth={STROKE}
          />
          <circle
            cx={SIZE / 2}
            cy={SIZE / 2}
            r={R}
            fill="none"
            stroke="currentColor"
            strokeWidth={STROKE}
            strokeLinecap="round"
            strokeDasharray={`${ARC} ${C}`}
          />
        </svg>
      )}
      <FilmIcon size={14} />
    </span>
  );
});
