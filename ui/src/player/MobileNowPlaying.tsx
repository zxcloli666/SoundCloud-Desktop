import { memo, type PointerEvent as ReactPointerEvent, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useBackHandler, useSlice } from '../core';
import type { PlayerTrackView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Link, usePathname } from '../router';
import {
  ChevronDownIcon,
  IconButton,
  imageProxyUrl,
  LyricsIcon,
  MusicNoteIcon,
  NextIcon,
  PrevIcon,
  QueueIcon,
  SafeImg,
} from '../ui';
import { DownloadBtn } from './PlayerDownload';
import { AddToPlaylistBtn, DislikeBtn, LikeBtn } from './PlayerReactions';
import { PlayerSeek } from './PlayerSeek';
import { PlayPauseBtn, RepeatBtn, ShuffleBtn } from './PlayerTransport';
import './MobileNowPlaying.css';

function sameTrackView(a: PlayerTrackView | undefined, b: PlayerTrackView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.urn === b.urn &&
    a.is_local === b.is_local &&
    a.title === b.title &&
    a.artist === b.artist &&
    a.cover_raw === b.cover_raw &&
    a.primary_artist_id === b.primary_artist_id &&
    a.user_urn === b.user_urn
  );
}

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const DISMISS_DRAG_PX = 96;

export const MobileNowPlaying = memo(function MobileNowPlaying({
  open,
  onClose,
  onOpenQueue,
}: {
  open: boolean;
  onClose: () => void;
  onOpenQueue?: () => void;
}) {
  const t = useT();
  const pathname = usePathname();
  const view = useSlice('ui.player_track', (v) => v, sameTrackView);
  const [drag, setDrag] = useState({ x: 0, y: 0 });
  const [dragging, setDragging] = useState(false);
  const dragRef = useRef<{
    pointerId: number;
    startX: number;
    startY: number;
    axis: 'x' | 'y' | null;
  } | null>(null);
  const prevPathRef = useRef(pathname);

  useBackHandler(open, onClose);

  useEffect(() => {
    if (!open) return;
    setDrag({ x: 0, y: 0 });
    setDragging(false);
    dragRef.current = null;
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [open, onClose]);

  useEffect(() => {
    if (!open) return;
    if (prevPathRef.current !== pathname) {
      prevPathRef.current = pathname;
      onClose();
    }
  }, [open, pathname, onClose]);

  const onPanelDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    const target = event.target;
    if (
      target instanceof Element &&
      target.closest('button, a, input, [role="slider"], [data-no-drag]')
    ) {
      return;
    }
    dragRef.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      axis: null,
    };
  };

  const onPanelMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const cur = dragRef.current;
    if (!cur || cur.pointerId !== event.pointerId) return;
    const dx = event.clientX - cur.startX;
    const dy = event.clientY - cur.startY;
    if (!cur.axis) {
      if (Math.abs(dx) < 8 && Math.abs(dy) < 8) return;
      cur.axis = Math.abs(dx) > Math.abs(dy) ? 'x' : 'y';
      event.currentTarget.setPointerCapture?.(event.pointerId);
      setDragging(true);
    }
    if (cur.axis === 'x') setDrag({ x: dx, y: 0 });
    else setDrag({ x: 0, y: Math.max(0, dy) });
  };

  const finishPanelDrag = (event: ReactPointerEvent<HTMLDivElement>) => {
    const cur = dragRef.current;
    if (!cur || cur.pointerId !== event.pointerId) return;
    dragRef.current = null;
    const dx = event.clientX - cur.startX;
    const dy = event.clientY - cur.startY;
    setDragging(false);
    setDrag({ x: 0, y: 0 });
    if (cur.axis === 'x') {
      if (Math.abs(dx) >= 64) {
        void rpc(dx < 0 ? 'player.next' : 'player.prev').catch(() => {});
      }
      return;
    }
    if (cur.axis === 'y' && dy >= DISMISS_DRAG_PX) onClose();
  };

  const cancelPanelDrag = (event: ReactPointerEvent<HTMLDivElement>) => {
    const cur = dragRef.current;
    if (!cur || cur.pointerId !== event.pointerId) return;
    dragRef.current = null;
    setDragging(false);
    setDrag({ x: 0, y: 0 });
  };

  const openQueue =
    onOpenQueue ??
    (() => {
      onClose();
      void rpc('ui.toggle_queue').catch(() => {});
    });

  if (!open) return null;

  const urn = view?.urn ?? null;
  const title = view?.title || t('nothingPlaying');
  const artist = view?.artist ?? '';
  const cover = imageProxyUrl(view?.cover_raw, 't500x500');
  const trackTo = view?.is_local ? '/offline' : urn ? `/track/${encodeURIComponent(urn)}` : null;
  const artistTo = view?.primary_artist_id
    ? `/artist/${encodeURIComponent(view.primary_artist_id)}`
    : view?.user_urn
      ? `/user/${encodeURIComponent(view.user_urn)}`
      : null;

  return createPortal(
    <div
      data-ui="mobile-now-playing"
      data-dragging={dragging ? '' : undefined}
      className="mnp"
      role="dialog"
      aria-modal="true"
      aria-label={title}
    >
      <div
        className="mnp-bg"
        style={cover ? { backgroundImage: `url(${cover})` } : undefined}
        aria-hidden="true"
      />
      <div className="mnp-veil" aria-hidden="true" />

      <div
        className="mnp-panel"
        style={
          drag.x !== 0 || drag.y !== 0
            ? { transform: `translate3d(${drag.x}px, ${drag.y}px, 0)` }
            : undefined
        }
        onPointerDown={onPanelDown}
        onPointerMove={onPanelMove}
        onPointerUp={finishPanelDrag}
        onPointerCancel={cancelPanelDrag}
      >
        <header className="mnp-top">
          <span className="mnp-grab" aria-hidden="true" />
          <IconButton
            variant="ghost"
            size="md"
            round
            aria-label={t('close')}
            title={t('close')}
            className="mnp-close"
            icon={<ChevronDownIcon size={22} />}
            onClick={onClose}
          />
          <IconButton
            variant="ghost"
            size="md"
            round
            aria-label={t('queue')}
            title={t('queue')}
            className="mnp-queue"
            icon={<QueueIcon size={20} />}
            onClick={openQueue}
          />
        </header>

        <div className="mnp-body">
          <div className="mnp-art">
            <div className="mnp-art-frame">
              {cover ? (
                <SafeImg
                  src={cover}
                  alt=""
                  decoding="async"
                  draggable={false}
                  fallback={
                    <span className="mnp-art-fb" aria-hidden="true">
                      <MusicNoteIcon size={64} />
                    </span>
                  }
                />
              ) : (
                <span className="mnp-art-fb" aria-hidden="true">
                  <MusicNoteIcon size={64} />
                </span>
              )}
            </div>
          </div>

          <div className="mnp-info">
            <div className="mnp-info__text">
              {trackTo ? (
                <Link
                  to={trackTo}
                  className="mnp-title"
                  data-ui="mnp-title"
                  onClick={() => onClose()}
                >
                  {title}
                </Link>
              ) : (
                <span className="mnp-title" data-ui="mnp-title">
                  {title}
                </span>
              )}
              {artistTo && artist ? (
                <Link
                  to={artistTo}
                  className="mnp-artist"
                  data-ui="mnp-artist"
                  onClick={() => onClose()}
                >
                  {artist}
                </Link>
              ) : (
                <span className="mnp-artist" data-ui="mnp-artist">
                  {artist}
                </span>
              )}
            </div>
            <div className="mnp-info__acts">
              <DownloadBtn />
              <LikeBtn />
            </div>
          </div>

          <div className="mnp-seek">
            <PlayerSeek />
          </div>

          <div className="mnp-controls" data-ui="player-transport">
            <ShuffleBtn />
            <IconButton
              variant="ghost"
              size="md"
              round
              aria-label={t('prev')}
              title={t('prev')}
              className="npb-btn"
              icon={<PrevIcon size={22} />}
              onClick={() => void rpc('player.prev').catch(() => {})}
            />
            <PlayPauseBtn />
            <IconButton
              variant="ghost"
              size="md"
              round
              aria-label={t('next')}
              title={t('next')}
              className="npb-btn"
              icon={<NextIcon size={22} />}
              onClick={() => void rpc('player.next').catch(() => {})}
            />
            <RepeatBtn />
          </div>

          <div className="mnp-actions">
            <DislikeBtn />
            <AddToPlaylistBtn />
            <IconButton
              variant="ghost"
              size="md"
              round
              aria-label={t('lyrics')}
              title={t('lyrics')}
              className="npb-btn"
              icon={<LyricsIcon size={18} />}
              onClick={() => {
                onClose();
                void rpc('ui.toggle_lyrics').catch(() => {});
              }}
            />
          </div>
        </div>
      </div>
    </div>,
    portalRoot(),
  );
});
