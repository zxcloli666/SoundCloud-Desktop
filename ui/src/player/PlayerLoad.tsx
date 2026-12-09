import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerLoadView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, LoaderIcon } from '../ui';
import './PlayerLoad.css';

const percentOf = (view: PlayerLoadView | undefined) => view?.percent ?? null;

export const PlayerArtLoad = memo(function PlayerArtLoad() {
  const t = useT();
  const percent = useSlice('ui.player_load', percentOf);
  if (percent === null) return null;
  return (
    <button
      type="button"
      className="npb-art-load"
      data-ui="player-load-cancel"
      title={t('cancelLoad')}
      aria-label={t('cancelLoad')}
      onClick={() => void rpc('player.cancel_load').catch(() => {})}
    >
      <span className="npb-art-load-value">
        {percent > 0 ? `${percent}%` : <LoaderIcon size={16} className="npb-art-load-spin" />}
      </span>
      <span className="npb-art-load-cancel">
        <CloseIcon size={14} />
      </span>
    </button>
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
