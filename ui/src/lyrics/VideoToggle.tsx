import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { VideoNow } from '../core/gen/rpc';
import { useT } from '../i18n';
import { canPlayH264, FilmIcon, VideoLoadRing } from '../ui';
import './VideoToggle.css';

type VideoBtnState = 'off' | 'none' | 'loading' | 'failed' | 'on';
type VideoSlotSummary = 'no-h264' | 'off' | 'loading' | 'ready' | 'failed' | 'none' | 'unknown';

const SIZE = 36;

function summarizeVideo(v: VideoNow | undefined, urn: string): VideoSlotSummary {
  if (!v) return 'unknown';
  if (!v.h264) return 'no-h264';
  if (v.track !== urn) return 'unknown';
  if (v.status === 'off') return 'off';
  if (v.status === 'loading' || (v.curtain.loading && v.host.startsWith('player-'))) {
    return 'loading';
  }
  if (v.status === 'ready') return 'ready';
  if (v.status === 'failed') return 'failed';
  if (v.status === 'none') return 'none';
  return 'unknown';
}

function resolveState(
  enabled: boolean,
  summary: VideoSlotSummary,
  isLocal: boolean,
  hasVideo: boolean,
): VideoBtnState {
  if (!enabled || summary === 'off') return 'off';
  if (summary === 'loading') return 'loading';
  if (summary === 'ready') return 'on';
  if (summary === 'failed') return 'failed';
  if (summary === 'none' || isLocal) return 'none';
  return hasVideo ? 'on' : 'none';
}

export const VideoToggle = memo(function VideoToggle({
  urn,
  isLocal,
  hasVideo,
  className,
}: {
  urn: string;
  isLocal: boolean;
  hasVideo: boolean;
  className?: string;
}) {
  const t = useT();
  const enabled = useSlice('settings.core', (s) => s?.video_enabled ?? true);
  const summary = useSlice('video.now', (v) => summarizeVideo(v, urn));

  if (!canPlayH264() || summary === 'no-h264') return null;

  const state = resolveState(enabled, summary, isLocal, hasVideo);
  const on = state !== 'off';
  const title =
    state === 'none'
      ? t('lyVideoNone')
      : state === 'loading'
        ? t('videoLoading')
        : state === 'failed'
          ? t('lyVideoFailed')
          : t('lyVideoToggle');

  const onClick = () => {
    if (state === 'failed') {
      void rpc('video.retry', { track: urn }).catch(() => {});
      return;
    }
    void rpc('settings.patch', { video_enabled: !enabled }).catch(() => {});
  };

  return (
    <button
      type="button"
      data-ui="lyrics-video-toggle"
      data-state={state}
      aria-label={title}
      aria-pressed={on}
      aria-busy={state === 'loading'}
      title={title}
      onClick={onClick}
      className={className ? `ly-vtoggle ${className}` : 'ly-vtoggle'}
    >
      {state === 'loading' && <VideoLoadRing size={SIZE} />}
      <span className={state === 'none' || state === 'failed' ? 'ly-vtoggle__dim' : ''}>
        <FilmIcon size={17} />
      </span>
      {state === 'failed' && <span className="ly-vtoggle__err" aria-hidden="true" />}
    </button>
  );
});
