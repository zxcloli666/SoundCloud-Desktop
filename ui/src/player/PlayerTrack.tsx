import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerTrackView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu/openMenu';
import { Link } from '../router';
import { imageProxyUrl, Marquee } from '../ui';

function sameTrackView(a: PlayerTrackView | undefined, b: PlayerTrackView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.urn === b.urn &&
    a.isLocal === b.isLocal &&
    a.title === b.title &&
    a.artist === b.artist &&
    a.coverRaw === b.coverRaw &&
    a.primaryArtistId === b.primaryArtistId &&
    a.userUrn === b.userUrn &&
    a.quality === b.quality
  );
}

export const PlayerTrack = memo(function PlayerTrack() {
  const t = useT();
  const view = useSlice('ui.player_track', (v) => v, sameTrackView);
  const urn = view?.urn ?? null;

  if (!urn || !view) {
    return (
      <div className="npb-meta">
        <div className="npb-art" data-ui="player-art">
          <div className="npb-artfb" />
        </div>
        <div className="npb-txt">
          <span className="npb-sub">
            <span>{t('nothingPlaying')}</span>
          </span>
        </div>
      </div>
    );
  }

  const title = view.title || t('nothingPlaying');
  const cover = imageProxyUrl(view.coverRaw);
  const trackTo = view.isLocal ? '/offline' : `/track/${encodeURIComponent(urn)}`;
  const artistTo = view.primaryArtistId
    ? `/artist/${encodeURIComponent(view.primaryArtistId)}`
    : view.userUrn
      ? `/user/${encodeURIComponent(view.userUrn)}`
      : null;

  return (
    <div
      className="npb-meta"
      onContextMenu={(e) => openTrackMenu(e, { urn, surface: 'player', above: true })}
    >
      <button
        type="button"
        className="npb-art"
        data-ui="player-art"
        aria-label={t('lyrics')}
        onClick={() => void rpc('ui.toggle_lyrics').catch(() => {})}
      >
        {cover ? (
          <img src={cover} alt="" decoding="async" draggable={false} />
        ) : (
          <div className="npb-artfb" />
        )}
        <span className="npb-ring" aria-hidden="true" />
        <span className="npb-eq" aria-hidden="true">
          <i />
          <i />
          <i />
          <i />
        </span>
      </button>

      <div className="npb-txt">
        <Link to={trackTo} className="npb-ttl" data-ui="player-title">
          <Marquee label={title}>{title}</Marquee>
        </Link>
        {artistTo && view.artist ? (
          <Link to={artistTo} className="npb-sub is-link">
            <Marquee label={view.artist} durationSec={12}>
              <span>{view.artist}</span>
            </Marquee>
          </Link>
        ) : (
          <span className="npb-sub">
            <span>{view.artist}</span>
          </span>
        )}
      </div>

      {view.isLocal ? (
        <div data-ui="player-quality" className="npb-qual-wrap">
          <span className="npb-qual">{t('localTrack')}</span>
        </div>
      ) : view.quality ? (
        <div data-ui="player-quality" className="npb-qual-wrap">
          <span className={view.quality === 'sq' ? 'npb-qual' : 'npb-qual is-hi'}>
            {view.quality.toUpperCase()}
          </span>
        </div>
      ) : null}
    </div>
  );
});
