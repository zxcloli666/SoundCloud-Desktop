import { memo } from 'react';
import { useSlice } from '../core';
import type { PlayerLoadView } from '../core/gen/rpc';
import { LoaderIcon } from '../ui';
import './PlayerLoad.css';

const percentOf = (view: PlayerLoadView | undefined) => view?.percent ?? null;

export const PlayerArtLoad = memo(function PlayerArtLoad() {
  const percent = useSlice('ui.player_load', percentOf);
  if (percent === null) return null;
  return (
    <span
      className="npb-art-load"
      role="progressbar"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent}
    >
      {percent > 0 ? `${percent}%` : <LoaderIcon size={16} className="npb-art-load-spin" />}
    </span>
  );
});

export const DockLoadRing = memo(function DockLoadRing() {
  const percent = useSlice('ui.player_load', percentOf);
  if (percent === null) return null;
  return (
    <svg className="npb-loadring" aria-hidden="true">
      <rect className="npb-loadring-track" pathLength={100} />
      <rect
        className="npb-loadring-fill"
        pathLength={100}
        style={{ strokeDashoffset: 100 - Math.max(2, percent) }}
      />
    </svg>
  );
});
