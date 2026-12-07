import { memo } from 'react';
import { useSlice } from '../core';
import type { VideoHost } from '../core/gen/rpc';
import { useT } from '../i18n';
import { FilmIcon } from './Icons';
import { VideoLoadRing } from './VideoLoadRing';
import './VideoSlot.css';

const SIZE = 34;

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
      {on && <VideoLoadRing size={SIZE} />}
      <FilmIcon size={14} />
    </span>
  );
});
