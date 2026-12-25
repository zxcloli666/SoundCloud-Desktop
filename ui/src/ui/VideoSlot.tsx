import { memo, useEffect, useId, useRef } from 'react';
import type { VideoHost } from '../core/gen/rpc';
import { registerVideoSlot } from './videoHost';
import './VideoSlot.css';

export type VideoSlotProps = {
  host: VideoHost;
  active?: boolean;
  dim?: boolean;
  className?: string;
};

export const VideoSlot = memo(function VideoSlot({
  host,
  active = true,
  dim = false,
  className,
}: VideoSlotProps) {
  const id = useId();
  const ref = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!active || !ref.current) return;
    return registerVideoSlot(id, host, ref.current);
  }, [active, host, id]);

  const cls = [
    'ui-vslot',
    host === 'room' || host === 'app-background' ? 'is-clear' : 'is-solid',
    dim || host === 'player-background' ? 'is-dim' : '',
    className ?? '',
  ]
    .filter(Boolean)
    .join(' ');

  return <div ref={ref} data-ui="track-video" data-place={host} className={cls} />;
});
