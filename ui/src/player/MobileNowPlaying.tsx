import { memo, type PointerEvent as ReactPointerEvent, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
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
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const pathname = usePathname();
  const view = useSlice('ui.player_track', (v) => v, sameTrackView);
  const [dragY, setDragY] = useState(0);
  const [dragging, setDragging] = useState(false);
  const dragRef = useRef<{ pointerId: number; startY: number } | null>(null);
  const prevPathRef = useRef(pathname);

  useEffect(() => {
    if (!open) return;
    setDragY(0);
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

  const onGrabDown = (event: ReactPointerEvent<HTMLElement>) => {
    if (event.button !== 0) return;
    const target = event.target;
    if (target instanceof Element && target.closest('button')) return;
    dragRef.current = { pointerId: event.pointerId, startY: event.clientY };
    event.currentTarget.setPointerCapture?.(event.pointerId);
    setDragging(true);
    setDragY(0);
  };

  const onGrabMove = (event: ReactPointerEvent<HTMLElement>) => {
    const cur = dragRef.current;
    if (!cur || cur.pointerId !== event.pointerId) return;
    setDragY(Math.max(0, event.clientY - cur.startY));
  };

  const finishGrab = (event: ReactPointerEvent<HTMLElement>) => {
    const cur = dragRef.current;
    if (!cur || cur.pointerId !== event.pointerId) return;
    dragRef.current = null;
    setDragging(false);
    const distance = Math.max(0, event.clientY - cur.startY);
    setDragY(0);
    if (distance >= DISMISS_DRAG_PX) onClose();
  };

  const cancelGrab = (event: ReactPointerEvent<HTMLElement>) => {
    const cur = dragRef.current;
    if (!cur || cur.pointerId !== event.pointerId) return;
    dragRef.current = null;
    setDragging(false);
    setDragY(0);
  };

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
    <div data-ui="mobile-now-playing" data-dragging={dragging ? '' : undefined} className="mnp">
      <div
        className="mnp-bg"
        style={cover ? { backgroundImage: `url(${cover})` } : undefined}
        aria-hidden="true"
      />
      <div className="mnp-veil" aria-hidden="true" />

      <div
        className="mnp-panel"
        style={dragY > 0 ? { transform: `translateY(${dragY}px)` } : undefined}
      >
        <header
          className="mnp-top"
          onPointerDown={onGrabDown}
          onPointerMove={onGrabMove}
          onPointerUp={finishGrab}
          onPointerCancel={cancelGrab}
        >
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
            <LikeBtn />
            <DislikeBtn />
            <DownloadBtn />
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
            <IconButton
              variant="ghost"
              size="md"
              round
              aria-label={t('queue')}
              title={t('queue')}
              className="npb-btn"
              icon={<QueueIcon size={18} />}
              onClick={() => {
                onClose();
                void rpc('ui.toggle_queue').catch(() => {});
              }}
            />
          </div>
        </div>
      </div>
    </div>,
    portalRoot(),
  );
});
