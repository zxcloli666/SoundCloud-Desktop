import { memo, type PointerEvent as ReactPointerEvent, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useBackHandler, useSlice } from '../core';
import type { PlayerTrackView, QueueListItem, QueueListView } from '../core/gen/rpc';
import { DeckSeek } from '../home/DeckControls';
import { DeckScene } from '../home/scene/DeckScene';
import { useT } from '../i18n';
import { Link, usePathname } from '../router';
import {
  ChevronDownIcon,
  IconButton,
  imageProxyUrl,
  LyricsIcon,
  Marquee,
  MusicNoteIcon,
  NextIcon,
  PrevIcon,
  QueueIcon,
  SafeImg,
} from '../ui';
import { DownloadBtn } from './PlayerDownload';
import { AddToPlaylistBtn, DislikeBtn, LikeBtn } from './PlayerReactions';
import { PlayPauseBtn, RepeatBtn, ShuffleBtn } from './PlayerTransport';
import '../home/DeckCenter.css';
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

function isTrackItem(item: QueueListItem): item is Extract<QueueListItem, { kind: 'track' }> {
  return item.kind === 'track';
}

function neighborCover(
  list: QueueListView | undefined,
  urn: string | null,
  delta: number,
): string | null {
  if (!list || !urn) return null;
  const tracks = list.items.filter(isTrackItem);
  const current = tracks.findIndex((item) => item.urn === urn && item.tone === 'now');
  const index = current >= 0 ? current : tracks.findIndex((item) => item.urn === urn);
  if (index < 0) return null;
  const target = tracks[index + delta];
  return target?.cover_raw ?? null;
}

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const DISMISS_DRAG_PX = 96;
const STEP_DRAG_PX = 58;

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
  const urn = view?.urn ?? null;
  const nextCoverRaw = useSlice('ui.queue_list', (list) => neighborCover(list, urn, 1));
  const prevCoverRaw = useSlice('ui.queue_list', (list) => neighborCover(list, urn, -1));
  const [drag, setDrag] = useState({ x: 0, y: 0 });
  const [dragging, setDragging] = useState(false);
  const dragRef = useRef<{
    pointerId: number;
    startX: number;
    startY: number;
    axis: 'x' | 'y' | null;
  } | null>(null);
  const artStepRef = useRef<-1 | 0 | 1>(0);
  const artStageRef = useRef<HTMLDivElement | null>(null);
  const prevPathRef = useRef(pathname);

  useBackHandler(open, onClose);

  useEffect(() => {
    if (!open) return;
    setDrag({ x: 0, y: 0 });
    setDragging(false);
    dragRef.current = null;
    artStepRef.current = 0;
  }, [open]);

  useEffect(() => {
    setDrag({ x: 0, y: 0 });
    setDragging(false);
    dragRef.current = null;
  }, [urn]);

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
    if (cur.axis === 'x') {
      if (Math.abs(dx) >= STEP_DRAG_PX) {
        artStepRef.current = dx < 0 ? 1 : -1;
        setDragging(false);
        setDrag({ x: dx, y: 0 });
        void rpc(dx < 0 ? 'player.next' : 'player.prev')
          .catch(() => {})
          .finally(() => {
            window.setTimeout(() => setDrag({ x: 0, y: 0 }), 240);
          });
        return;
      }
      setDragging(false);
      setDrag({ x: 0, y: 0 });
      return;
    }
    setDragging(false);
    setDrag({ x: 0, y: 0 });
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

  const title = view?.title || t('nothingPlaying');
  const artist = view?.artist ?? '';
  const cover = imageProxyUrl(view?.cover_raw, 't500x500');
  const adjacentRaw = drag.x < 0 ? nextCoverRaw : drag.x > 0 ? prevCoverRaw : null;
  const adjacentCover = imageProxyUrl(adjacentRaw, 't500x500');
  const trackTo = view?.is_local ? '/offline' : urn ? `/track/${encodeURIComponent(urn)}` : null;
  const artistTo = view?.primary_artist_id
    ? `/artist/${encodeURIComponent(view.primary_artist_id)}`
    : view?.user_urn
      ? `/user/${encodeURIComponent(view.user_urn)}`
      : null;
  const artEnter =
    artStepRef.current > 0
      ? 'mnp-art-enter-next'
      : artStepRef.current < 0
        ? 'mnp-art-enter-prev'
        : '';
  const stageWidth = artStageRef.current?.getBoundingClientRect().width ?? 0;
  const dragRatio = drag.x !== 0 && stageWidth > 0 ? Math.min(1, Math.abs(drag.x) / stageWidth) : 0;
  const currentScale = 1 - 0.18 * dragRatio;
  const currentOpacity = 1 - 0.12 * dragRatio;
  const adjacentScale = 0.74 + 0.26 * dragRatio;
  const adjacentOpacity = 0.35 + 0.65 * dragRatio;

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
        style={drag.y !== 0 ? { transform: `translate3d(0, ${drag.y}px, 0)` } : undefined}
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
            <DeckScene />
            <div
              ref={artStageRef}
              className="mnp-art-stage"
              style={drag.x !== 0 ? { transform: `translate3d(${drag.x}px, 0, 0)` } : undefined}
            >
              <div
                key={`${urn ?? 'none'}:${cover ?? ''}`}
                className={artEnter ? `mnp-art-frame ${artEnter}` : 'mnp-art-frame'}
                style={
                  drag.x !== 0
                    ? { transform: `scale(${currentScale})`, opacity: currentOpacity }
                    : undefined
                }
              >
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
              {adjacentCover && (
                <div
                  className={
                    drag.x < 0
                      ? 'mnp-art-frame mnp-art-adjacent is-next'
                      : 'mnp-art-frame mnp-art-adjacent is-prev'
                  }
                  style={{
                    transform: `scale(${adjacentScale})`,
                    opacity: adjacentOpacity,
                  }}
                >
                  <SafeImg
                    src={adjacentCover}
                    alt=""
                    decoding="async"
                    draggable={false}
                    fallback={
                      <span className="mnp-art-fb" aria-hidden="true">
                        <MusicNoteIcon size={64} />
                      </span>
                    }
                  />
                </div>
              )}
            </div>
          </div>

          <div className="mnp-info">
            <div className="mnp-info__text">
              {trackTo ? (
                <Link to={trackTo} className="mnp-title" onClick={() => onClose()}>
                  <Marquee label={title}>
                    <span data-ui="mnp-title">{title}</span>
                  </Marquee>
                </Link>
              ) : (
                <span className="mnp-title">
                  <Marquee label={title}>
                    <span data-ui="mnp-title">{title}</span>
                  </Marquee>
                </span>
              )}
              {artistTo && artist ? (
                <Link to={artistTo} className="mnp-artist" onClick={() => onClose()}>
                  <Marquee label={artist} durationSec={12}>
                    <span data-ui="mnp-artist">{artist}</span>
                  </Marquee>
                </Link>
              ) : (
                <span className="mnp-artist">
                  <Marquee label={artist} durationSec={12}>
                    <span data-ui="mnp-artist">{artist}</span>
                  </Marquee>
                </span>
              )}
            </div>
            <div className="mnp-info__acts" data-ui="mnp-like-download">
              <DownloadBtn />
              <LikeBtn />
            </div>
          </div>

          <div className="mnp-seek" data-ui="player-seek">
            <DeckSeek />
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
