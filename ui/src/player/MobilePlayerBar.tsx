import {
  memo,
  type MouseEvent as ReactMouseEvent,
  type PointerEvent as ReactPointerEvent,
  useRef,
} from 'react';
import { rpc, useSlice } from '../core';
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

export const MobilePlayerBar = memo(function MobilePlayerBar({
  onExpand,
}: {
  onExpand?: () => void;
} = {}) {
  const t = useT();
  const view = useSlice('ui.player_track', (v) => v, sameTrackView);
  const urn = view?.urn ?? null;
  const title = view?.title || t('nothingPlaying');
  const artist = view?.artist ?? '';
  const cover = imageProxyUrl(view?.cover_raw, 't200x200');
  const swipeRef = useRef<{ id: number; x: number; y: number } | null>(null);
  const swipedRef = useRef(false);

  const onRowDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    const target = event.target;
    if (
      target instanceof Element &&
      target.closest('button, a, input, [role="slider"], [data-no-drag]')
    ) {
      return;
    }
    swipedRef.current = false;
    swipeRef.current = { id: event.pointerId, x: event.clientX, y: event.clientY };
  };

  const onRowUp = (event: ReactPointerEvent<HTMLDivElement>) => {
    const start = swipeRef.current;
    if (!start || start.id !== event.pointerId) return;
    swipeRef.current = null;
    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    if (Math.abs(dx) > 48 && Math.abs(dx) > Math.abs(dy)) {
      swipedRef.current = true;
      void rpc(dx < 0 ? 'player.next' : 'player.prev').catch(() => {});
      return;
    }
    if (dy < -40 && Math.abs(dy) > Math.abs(dx)) {
      swipedRef.current = true;
      onExpand?.();
    }
  };

  const onRowCancel = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (swipeRef.current?.id === event.pointerId) swipeRef.current = null;
  };

  const onRowClickCapture = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (!swipedRef.current) return;
    swipedRef.current = false;
    event.stopPropagation();
  };

  return (
    <div data-ui="mobile-player-bar" className="mpb">
      <div
        className="mpb-row"
        onPointerDown={onRowDown}
        onPointerUp={onRowUp}
        onPointerCancel={onRowCancel}
        onClickCapture={onRowClickCapture}
      >
        <div key={urn ?? 'none'} className="mpb-main">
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
