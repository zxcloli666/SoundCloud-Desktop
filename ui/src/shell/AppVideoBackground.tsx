import { memo } from 'react';
import { useSlice } from '../core';
import { useReducedMotion, VideoSlot } from '../ui';
import './AppVideoBackground.css';

export const AppVideoBackground = memo(function AppVideoBackground() {
  const reduced = useReducedMotion();
  const enabled = useSlice('settings.core', (s) => s?.video_enabled ?? true);
  const appBg = useSlice('settings.core', (s) => s?.video_app_background ?? true);
  const h264 = useSlice('video.now', (v) => v?.h264 ?? true);
  const shown = useSlice(
    'video.now',
    (v) => v?.host === 'app-background' && Boolean(v?.curtain.shown),
  );
  const active = enabled && appBg && h264 && !reduced;

  if (!active) return null;

  return (
    <div
      data-ui="app-video-bg"
      data-shown={shown ? '1' : undefined}
      className="sh-vid-bg"
      aria-hidden="true"
    >
      <VideoSlot host="app-background" active={active} className="sh-vid-bg__slot" />
      <div className="sh-vid-bg__veil">
        <div className="sh-vid-bg__tint" />
        <div className="sh-vid-bg__vignette" />
        <div className="sh-vid-bg__leg-top" />
        <div className="sh-vid-bg__leg-bot" />
        <div className="sh-vid-bg__leg-left" />
      </div>
    </div>
  );
});
