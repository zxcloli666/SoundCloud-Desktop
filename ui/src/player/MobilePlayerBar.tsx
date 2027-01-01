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
  onPull,
}: {
  onPull?: (offset: number, phase: 'move' | 'release' | 'cancel') => void;
} = {}) {
  const t = useT();
  const view = useSlice('ui.player_track', (v) => v, sameTrackView);
  const urn = view?.urn ?? null;
  const title = view?.title || t('nothingPlaying');
  const artist = view?.artist ?? '';
  const cover = imageProxyUrl(view?.cover_raw, 't200x200');
  const swipeRef = useRef<{
    id: number;
    x: number;
    y: number;
    axis: 'x' | 'y' | null;
  } | null>(null);
  const swipedRef = useRef(false);

  const onBarDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    // A previous swipe must not swallow the next tap on a control.
    swipedRef.current = false;
    const target = event.target;
    if (
      target instanceof Element &&
      target.closest('button, a, input, [role="slider"], [data-no-drag]')
    ) {
      return;
    }
    swipeRef.current = {
      id: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      axis: null,
    };
  };

  const onBarMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const start = swipeRef.current;
    if (!start || start.id !== event.pointerId) return;
    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    if (!start.axis) {
      if (Math.abs(dx) < 8 && Math.abs(dy) < 8) return;
      start.axis = Math.abs(dx) > Math.abs(dy) * 1.1 ? 'x' : 'y';
      event.currentTarget.setPointerCapture?.(event.pointerId);
    }
    if (start.axis === 'x') return;
    if (dy < -8) {
      swipedRef.current = true;
      onPull?.(Math.min(0, dy), 'move');
    } else if (dy >= 0 && swipedRef.current) {
      onPull?.(0, 'move');
    }
  };

  const onBarUp = (event: ReactPointerEvent<HTMLDivElement>) => {
    const start = swipeRef.current;
    if (!start || start.id !== event.pointerId) return;
    swipeRef.current = null;
    if (event.currentTarget.hasPointerCapture?.(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    if (start.axis === 'x') {
      onPull?.(0, 'cancel');
      if (Math.abs(dx) > 48) {
        swipedRef.current = true;
        void rpc(dx < 0 ? 'player.next' : 'player.prev').catch(() => {});
      }
      return;
    }
    if (start.axis === 'y') {
      onPull?.(Math.min(0, dy), 'release');
    }
  };

  const onBarCancel = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (swipeRef.current?.id !== event.pointerId) return;
    swipeRef.current = null;
    onPull?.(0, 'cancel');
  };

  const onBarClickCapture = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (!swipedRef.current) return;
    swipedRef.current = false;
    event.stopPropagation();
  };

  return (
    <div
      data-ui="mobile-player-bar"
      className="mpb"
      onPointerDown={onBarDown}
      onPointerMove={onBarMove}
      onPointerUp={onBarUp}
      onPointerCancel={onBarCancel}
      onClickCapture={onBarClickCapture}
    >
      <div className="mpb-row">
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
