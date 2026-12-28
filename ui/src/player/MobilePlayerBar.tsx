import { memo } from 'react';
import { useSlice } from '../core';
import type { PlayerTrackView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { imageProxyUrl, MusicNoteIcon, SafeImg } from '../ui';
import { DownloadBtn } from './PlayerDownload';
import { LikeBtn } from './PlayerReactions';
import { PlayerSeek } from './PlayerSeek';
import { PlayPauseBtn } from './PlayerTransport';
import './MobilePlayerBar.css';

function sameTrackView(a: PlayerTrackView | undefined, b: PlayerTrackView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.urn === b.urn && a.title === b.title && a.artist === b.artist && a.cover_raw === b.cover_raw
  );
}

export const MobilePlayerBar = memo(function MobilePlayerBar() {
  const t = useT();
  const view = useSlice('ui.player_track', (v) => v, sameTrackView);
  const urn = view?.urn ?? null;
  const title = view?.title || t('nothingPlaying');
  const artist = view?.artist ?? '';
  const cover = imageProxyUrl(view?.cover_raw, 't200x200');

  return (
    <div data-ui="mobile-player-bar" className="mpb">
      <div className="mpb-row">
        <div className="mpb-cover" data-ui="player-art">
          {cover ? (
            <SafeImg
              src={cover}
              alt=""
              decoding="async"
              draggable={false}
              fallback={
                <span className="mpb-cover-fb" aria-hidden="true">
                  <MusicNoteIcon size={20} />
                </span>
              }
            />
          ) : (
            <span className="mpb-cover-fb" aria-hidden="true">
              <MusicNoteIcon size={20} />
            </span>
          )}
        </div>

        <div className="mpb-text">
          <span data-ui="player-title" className="mpb-title">
            {title}
          </span>
          {urn && artist ? (
            <span data-ui="player-artist" className="mpb-artist">
              {artist}
            </span>
          ) : null}
        </div>

        <div className="mpb-actions">
          <DownloadBtn />
          <LikeBtn />
          <PlayPauseBtn />
        </div>
      </div>

      <PlayerSeek />
    </div>
  );
});
