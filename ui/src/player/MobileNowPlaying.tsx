import {
  memo,
  type PointerEvent as ReactPointerEvent,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';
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

export type MobilePullState = 'idle' | 'dragging' | 'closing';

export const MobileNowPlaying = memo(function MobileNowPlaying({
  open,
  onClose,
  onOpenQueue,
  pullDistance = 0,
  pullState = 'idle',
}: {
  open: boolean;
  onClose: () => void;
  onOpenQueue?: () => void;
  pullDistance?: number;
  pullState?: MobilePullState;
}) {
  const t = useT();
  const pathname = usePathname();
  const view = useSlice('ui.player_track', (v) => v, sameTrackView);
  const urn = view?.urn ?? null;
  const cover = imageProxyUrl(view?.cover_raw, 't500x500');
  const nextCoverRaw = useSlice('ui.queue_list', (list) => neighborCover(list, urn, 1));
  const prevFromQueue = useSlice('ui.queue_list', (list) => neighborCover(list, urn, -1));
  const prevFromHead = useSlice('ui.queue_head', (head) => head?.prev_cover_raw ?? null);
  const prevCoverRaw = prevFromQueue ?? prevFromHead;
  const [drag, setDrag] = useState({ x: 0, y: 0 });
  const [dragging, setDragging] = useState(false);
  const [rendered, setRendered] = useState(open);
  const [closing, setClosing] = useState(false);
  const [opening, setOpening] = useState(open);
  const [background, setBackground] = useState<{ current: string | null; previous: string | null }>(
    () => ({ current: cover, previous: null }),
  );
  const bgTimerRef = useRef<number | null>(null);
  const dragRef = useRef<{
    pointerId: number;
    startX: number;
    startY: number;
    axis: 'x' | 'y' | null;
  } | null>(null);
  const artStepRef = useRef<-1 | 0 | 1>(0);
  const artStageRef = useRef<HTMLDivElement | null>(null);
  const closeTimerRef = useRef<number | null>(null);
  const openTimerRef = useRef<number | null>(null);
  const prevOpenRef = useRef(false);
  const prevPullRef = useRef<MobilePullState>('idle');
  const wasPullingRef = useRef(false);
  const skipCloseAfterPullRef = useRef(false);
  const onCloseRef = useRef(onClose);
  onCloseRef.current = onClose;
  const prevPathRef = useRef(pathname);

  const stopOpeningAnimation = useCallback(() => {
    if (openTimerRef.current !== null) {
      window.clearTimeout(openTimerRef.current);
      openTimerRef.current = null;
    }
    setOpening(false);
  }, []);

  const beginClose = useCallback(() => {
    if (closeTimerRef.current !== null) return;
    if (openTimerRef.current !== null) {
      window.clearTimeout(openTimerRef.current);
      openTimerRef.current = null;
    }
    setOpening(false);
    setDragging(false);
    setDrag({ x: 0, y: 0 });
    dragRef.current = null;
    setClosing(true);
    closeTimerRef.current = window.setTimeout(() => {
      closeTimerRef.current = null;
      setRendered(false);
      setClosing(false);
      onCloseRef.current();
    }, 300);
  }, []);

  useBackHandler(open, beginClose);

  useEffect(() => {
    const prev = prevPullRef.current;
    prevPullRef.current = pullState;
    if (pullState === 'dragging' || pullState === 'closing') {
      if (closeTimerRef.current !== null) {
        window.clearTimeout(closeTimerRef.current);
        closeTimerRef.current = null;
      }
      if (openTimerRef.current !== null) {
        window.clearTimeout(openTimerRef.current);
        openTimerRef.current = null;
      }
      setOpening(false);
      setClosing(false);
      setRendered(true);
      if (pullState === 'dragging') wasPullingRef.current = true;
      return;
    }
    if (!open && (prev === 'closing' || prev === 'dragging')) {
      skipCloseAfterPullRef.current = true;
      setRendered(false);
      setClosing(false);
      setOpening(false);
      wasPullingRef.current = false;
    }
  }, [pullState, open]);

  useEffect(() => {
    const wasOpen = prevOpenRef.current;
    prevOpenRef.current = open;
    if (open) {
      if (closeTimerRef.current !== null) {
        window.clearTimeout(closeTimerRef.current);
        closeTimerRef.current = null;
      }
      setRendered(true);
      setClosing(false);
      setDrag({ x: 0, y: 0 });
      setDragging(false);
      dragRef.current = null;
      if (!wasOpen) {
        if (wasPullingRef.current) {
          wasPullingRef.current = false;
          if (openTimerRef.current !== null) {
            window.clearTimeout(openTimerRef.current);
            openTimerRef.current = null;
          }
          setOpening(false);
        } else {
          setOpening(true);
          if (openTimerRef.current !== null) window.clearTimeout(openTimerRef.current);
          openTimerRef.current = window.setTimeout(() => {
            openTimerRef.current = null;
            setOpening(false);
          }, 340);
        }
      }
      return;
    }
    if (skipCloseAfterPullRef.current) {
      skipCloseAfterPullRef.current = false;
      return;
    }
    if (pullState !== 'idle') return;
    if (!rendered) return;
    stopOpeningAnimation();
    if (!urn) {
      if (closeTimerRef.current !== null) {
        window.clearTimeout(closeTimerRef.current);
        closeTimerRef.current = null;
      }
      setRendered(false);
      setClosing(false);
      return;
    }
    if (closeTimerRef.current !== null) return;
    setDragging(false);
    setDrag({ x: 0, y: 0 });
    dragRef.current = null;
    setClosing(true);
    closeTimerRef.current = window.setTimeout(() => {
      closeTimerRef.current = null;
      setRendered(false);
      setClosing(false);
    }, 300);
  }, [open, rendered, urn, pullState, stopOpeningAnimation]);

  useEffect(
    () => () => {
      if (closeTimerRef.current !== null) window.clearTimeout(closeTimerRef.current);
      if (openTimerRef.current !== null) window.clearTimeout(openTimerRef.current);
      if (bgTimerRef.current !== null) window.clearTimeout(bgTimerRef.current);
    },
    [],
  );

  useEffect(() => {
    setBackground((prev) => {
      if (prev.current === cover) return prev;
      return { current: cover, previous: prev.current };
    });
    if (bgTimerRef.current !== null) {
      window.clearTimeout(bgTimerRef.current);
      bgTimerRef.current = null;
    }
    bgTimerRef.current = window.setTimeout(() => {
      bgTimerRef.current = null;
      setBackground((prev) => (prev.previous ? { ...prev, previous: null } : prev));
    }, 560);
  }, [cover]);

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
        beginClose();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [open, beginClose]);

  useEffect(() => {
    if (!open) {
      prevPathRef.current = pathname;
      return;
    }
    if (prevPathRef.current !== pathname) {
      prevPathRef.current = pathname;
      beginClose();
    }
  }, [open, pathname, beginClose]);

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
      stopOpeningAnimation();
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
    if (cur.axis === 'y' && dy >= DISMISS_DRAG_PX) {
      beginClose();
      return;
    }
    setDragging(false);
    setDrag({ x: 0, y: 0 });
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
      beginClose();
      void rpc('ui.toggle_queue').catch(() => {});
    });

  const pulling = !open && pullState === 'dragging' && pullDistance > 0;
  const pullClosing =
    !open &&
    (pullState === 'closing' ||
      (pullState === 'idle' &&
        (prevPullRef.current === 'closing' || prevPullRef.current === 'dragging')));
  if (!rendered && !pulling && !pullClosing) return null;

  const title = view?.title || t('nothingPlaying');
  const artist = view?.artist ?? '';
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
  const adjacentScale = 0.68 + 0.32 * dragRatio;
  const adjacentOpacity = Math.min(1, dragRatio * 1.35);

  return createPortal(
    <div
      data-ui="mobile-now-playing"
      data-dragging={dragging ? '' : undefined}
      className={
        pullClosing
          ? 'mnp is-closing'
          : pulling
            ? 'mnp is-pulling'
            : closing
              ? 'mnp is-closing'
              : dragging
                ? 'mnp is-dragging'
                : opening
                  ? 'mnp is-opening'
                  : 'mnp'
      }
      style={
        pulling
          ? { transform: `translate3d(0, calc(100% - ${pullDistance}px), 0)` }
          : closing || pullClosing
            ? { transform: 'translate3d(0, 100%, 0)' }
            : drag.y !== 0
              ? { transform: `translate3d(0, ${drag.y}px, 0)` }
              : undefined
      }
      role="dialog"
      aria-modal="true"
      aria-label={title}
    >
      {background.previous && background.previous !== background.current && (
        <div
          key={`prev:${background.previous}`}
          className="mnp-bg is-leaving"
          style={{ backgroundImage: `url(${background.previous})` }}
          aria-hidden="true"
        />
      )}
      {background.current && (
        <div
          key={`cur:${background.current}`}
          className="mnp-bg is-entering"
          style={{ backgroundImage: `url(${background.current})` }}
          aria-hidden="true"
        />
      )}
      <div className="mnp-veil" aria-hidden="true" />

      <div
        className="mnp-panel"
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
            onClick={beginClose}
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
                <Link to={trackTo} className="mnp-title" onClick={beginClose}>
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
                <Link to={artistTo} className="mnp-artist" onClick={beginClose}>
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
