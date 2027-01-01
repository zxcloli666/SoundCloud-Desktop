import {
  type CSSProperties,
  memo,
  type PointerEvent as ReactPointerEvent,
  type RefObject,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';
import { rpc, setBackgroundFrozen, useBackHandler, useSlice } from '../core';
import type { PlayerTrackView } from '../core/gen/rpc';
import { DeckSeek } from '../home/DeckControls';
import { DeckScene } from '../home/scene/DeckScene';
import { useT } from '../i18n';
import { Link, usePathname } from '../router';
import {
  ChevronDownIcon,
  IconButton,
  imageProxyUrl,
  imageProxyVariant,
  LyricsIcon,
  Marquee,
  MusicNoteIcon,
  NextIcon,
  PrevIcon,
  QueueIcon,
  SafeImg,
} from '../ui';
import { setMobilePlayerOpen } from './mobilePlayerOpen';
import { DownloadBtn } from './PlayerDownload';
import { AddToPlaylistBtn, DislikeBtn, LikeBtn } from './PlayerReactions';
import { PlayPauseBtn, RepeatBtn, ShuffleBtn } from './PlayerTransport';
import { type ArtSettle, artSettleStyles, useArtworkSettle } from './useArtworkSettle';
import { useCoverCrossfade } from './useCoverCrossfade';
import { useQueueNeighborCovers } from './useQueueNeighborCovers';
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

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const DISMISS_DRAG_PX = 96;
const STEP_DRAG_PX = 58;

function adjacentShift(side: 1 | -1): string {
  return side > 0
    ? 'translate3d(calc(100% + 16px), 0, 0)'
    : 'translate3d(calc(-100% - 16px), 0, 0)';
}

const ArtImage = memo(function ArtImage({ cover }: { cover: string | null }) {
  return cover ? (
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
  );
});

export type MobilePullState = 'idle' | 'dragging' | 'closing';

export const MobileNowPlaying = memo(function MobileNowPlaying({
  open,
  onClose,
  onOpenQueue,
  pullDistance = 0,
  pullState = 'idle',
  pullRootRef,
}: {
  open: boolean;
  onClose: () => void;
  onOpenQueue?: () => void;
  pullDistance?: number;
  pullState?: MobilePullState;
  pullRootRef?: RefObject<HTMLDivElement | null>;
}) {
  const t = useT();
  const pathname = usePathname();
  const view = useSlice('ui.player_track', (v) => v, sameTrackView);
  const urn = view?.urn ?? null;
  const cover = imageProxyUrl(view?.cover_raw, 't500x500');
  const { next: nextCoverRaw, prev: prevCoverRaw } = useQueueNeighborCovers();
  const [swipe, setSwipe] = useState<'next' | 'prev' | null>(null);
  const [dragging, setDragging] = useState(false);
  const [dragAxis, setDragAxis] = useState<'x' | 'y' | null>(null);
  const [rotation, setRotation] = useState(0);
  const [rendered, setRendered] = useState(open);
  const [closing, setClosing] = useState(false);
  const [opening, setOpening] = useState(open);
  const [sceneOn, setSceneOn] = useState(false);
  const [pullSettling, setPullSettling] = useState(false);
  const pullTimerRef = useRef<number | null>(null);
  const { settle: artSettle, startSettle, clearSettle } = useArtworkSettle(urn);
  const artSettleRef = useRef<ArtSettle | null>(artSettle);
  artSettleRef.current = artSettle;
  const prevSettleRef = useRef<ArtSettle | null>(null);
  const prevSettle = prevSettleRef.current;
  const rotating = Boolean(prevSettle && !artSettle && prevSettle.outgoingUrn !== urn);
  const effectiveRotation = rotating
    ? prevSettle?.swipe === 'next'
      ? (rotation + 1) % 3
      : (rotation + 2) % 3
    : rotation;
  const curIdx = effectiveRotation;
  const nextIdx = (curIdx + 1) % 3;
  const prevIdx = (curIdx + 2) % 3;
  const settleCoverRef = useRef<{ urn: string | null; cover: string | null }>({
    urn: null,
    cover: null,
  });
  const incomingCover =
    artSettle && artSettle.outgoingUrn !== urn && artSettle.outgoingUrn !== null
      ? artSettle.incomingCover
      : null;
  const cachedCover =
    incomingCover ?? (settleCoverRef.current.urn === urn ? settleCoverRef.current.cover : null);
  const resolvedCover = cover ?? cachedCover;
  const backgroundCover = imageProxyVariant(resolvedCover, 't200x200') ?? resolvedCover;
  const background = useCoverCrossfade(backgroundCover);
  const dragRef = useRef<{
    pointerId: number;
    startX: number;
    startY: number;
    axis: 'x' | 'y' | null;
    x: number;
    y: number;
  } | null>(null);
  const rootRef = useRef<HTMLDivElement | null>(null);
  const setRoot = useCallback(
    (node: HTMLDivElement | null) => {
      rootRef.current = node;
      if (pullRootRef) pullRootRef.current = node;
    },
    [pullRootRef],
  );
  const artStageRef = useRef<HTMLDivElement | null>(null);
  const slotRefs = useRef<Array<HTMLDivElement | null>>([]);
  const swipeRef = useRef<'next' | 'prev' | null>(null);
  const dragXRef = useRef(0);
  const stageWidthRef = useRef(0);
  const closeTimerRef = useRef<number | null>(null);
  const openTimerRef = useRef<number | null>(null);
  const prevOpenRef = useRef(false);
  const prevPullRef = useRef<MobilePullState>('idle');
  const wasPullingRef = useRef(false);
  const skipCloseAfterPullRef = useRef(false);
  const onCloseRef = useRef(onClose);
  onCloseRef.current = onClose;
  const prevPathRef = useRef(pathname);

  const resetDragStyles = useCallback(() => {
    dragXRef.current = 0;
    swipeRef.current = null;
    setDragAxis(null);
    rootRef.current?.style.removeProperty('transform');
    artStageRef.current?.style.removeProperty('transform');
    for (const el of slotRefs.current) {
      if (!el) continue;
      el.style.removeProperty('transform');
      el.style.removeProperty('opacity');
    }
  }, []);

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
    setSwipe(null);
    resetDragStyles();
    clearSettle();
    dragRef.current = null;
    setClosing(true);
    closeTimerRef.current = window.setTimeout(() => {
      closeTimerRef.current = null;
      setRendered(false);
      setClosing(false);
      onCloseRef.current();
    }, 300);
  }, [clearSettle, resetDragStyles]);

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
      // This effect also runs when `urn` changes while the player is already
      // open; do not reset the active drag/settle styles in that case.
      if (wasOpen) return;
      if (closeTimerRef.current !== null) {
        window.clearTimeout(closeTimerRef.current);
        closeTimerRef.current = null;
      }
      setRendered(true);
      setClosing(false);
      setSwipe(null);
      setDragging(false);
      resetDragStyles();
      dragRef.current = null;
      if (!wasOpen) {
        if (wasPullingRef.current) {
          wasPullingRef.current = false;
          if (openTimerRef.current !== null) {
            window.clearTimeout(openTimerRef.current);
            openTimerRef.current = null;
          }
          setOpening(false);
          setPullSettling(true);
          if (pullTimerRef.current !== null) window.clearTimeout(pullTimerRef.current);
          pullTimerRef.current = window.setTimeout(() => {
            pullTimerRef.current = null;
            setPullSettling(false);
          }, 340);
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
    setSwipe(null);
    resetDragStyles();
    dragRef.current = null;
    setClosing(true);
    closeTimerRef.current = window.setTimeout(() => {
      closeTimerRef.current = null;
      setRendered(false);
      setClosing(false);
    }, 300);
  }, [open, rendered, urn, pullState, stopOpeningAnimation, resetDragStyles]);

  useEffect(
    () => () => {
      if (closeTimerRef.current !== null) window.clearTimeout(closeTimerRef.current);
      if (openTimerRef.current !== null) window.clearTimeout(openTimerRef.current);
      if (pullTimerRef.current !== null) window.clearTimeout(pullTimerRef.current);
    },
    [],
  );

  useEffect(() => {
    void urn;
    setDragging(false);
    setSwipe(null);
    if (!artSettleRef.current) {
      resetDragStyles();
    } else {
      dragXRef.current = 0;
      swipeRef.current = null;
      setDragAxis(null);
    }
    dragRef.current = null;
  }, [urn, resetDragStyles]);

  useEffect(() => {
    if (incomingCover && urn) settleCoverRef.current = { urn, cover: incomingCover };
  }, [incomingCover, urn]);

  useEffect(() => {
    const active = Boolean(open || rendered);
    setMobilePlayerOpen(active);
    if (active) document.documentElement.dataset.mobilePlayer = '1';
    else delete document.documentElement.dataset.mobilePlayer;
  }, [open, rendered]);

  const settledOpen = Boolean(
    open &&
      rendered &&
      !opening &&
      !pullSettling &&
      !closing &&
      !(dragging && dragAxis === 'y') &&
      !(pullState === 'closing' || (pullState === 'dragging' && !open)) &&
      !pullDistance,
  );
  useLayoutEffect(() => {
    const root = document.documentElement;
    if (settledOpen) root.dataset.mobilePlayerSettled = '1';
    else delete root.dataset.mobilePlayerSettled;
    setBackgroundFrozen(settledOpen);
  }, [settledOpen]);

  // Commit the role rotation after the frame that swaps adjacent/current
  // classes has been painted with transitions disabled; otherwise CSS would
  // animate the local transform back to zero and reverse the card direction.
  useEffect(() => {
    const prev = prevSettleRef.current;
    prevSettleRef.current = artSettle;
    if (prev && !artSettle && prev.outgoingUrn !== urn) {
      setRotation((r) => (prev.swipe === 'next' ? (r + 1) % 3 : (r + 2) % 3));
    }
  }, [artSettle, urn]);

  useEffect(() => {
    if (!open || !rendered) {
      setSceneOn(false);
      return;
    }
    if (!settledOpen || dragging) return;
    // Creating the second WebGL context and compiling its shader costs tens
    // of milliseconds; delay it until the opening animation has settled.
    const timer = window.setTimeout(() => setSceneOn(true), 450);
    return () => window.clearTimeout(timer);
  }, [open, rendered, settledOpen, dragging]);

  useEffect(
    () => () => {
      setMobilePlayerOpen(false);
      setBackgroundFrozen(false);
      delete document.documentElement.dataset.mobilePlayer;
      delete document.documentElement.dataset.mobilePlayerSettled;
    },
    [],
  );

  useEffect(() => {
    if (!open) return;
    const urls = new Set<string>();
    for (const raw of [view?.cover_raw ?? null, nextCoverRaw, prevCoverRaw]) {
      const url = imageProxyUrl(raw, 't500x500');
      if (url) urls.add(url);
    }
    for (const url of urls) {
      const img = new Image();
      img.decoding = 'async';
      img.src = url;
      void img.decode?.().catch(() => {});
    }
  }, [open, view?.cover_raw, nextCoverRaw, prevCoverRaw]);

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

  const applyHorizontalDrag = (dx: number) => {
    dragXRef.current = dx;
    const width = stageWidthRef.current || 1;
    const ratio = Math.min(1, Math.abs(dx) / width);
    if (artStageRef.current) {
      artStageRef.current.style.transform = `translate3d(${dx}px, 0, 0)`;
    }
    const currentEl = slotRefs.current[curIdx];
    if (currentEl) {
      currentEl.style.transform = `scale(${1 - 0.18 * ratio})`;
      currentEl.style.opacity = String(1 - 0.12 * ratio);
    }
    const adjacent =
      swipeRef.current === 'next'
        ? slotRefs.current[nextIdx]
        : swipeRef.current === 'prev'
          ? slotRefs.current[prevIdx]
          : null;
    if (adjacent) {
      const side = swipeRef.current === 'next' ? 1 : -1;
      adjacent.style.transform = `${adjacentShift(side)} scale(${0.68 + 0.32 * ratio})`;
      adjacent.style.opacity = String(Math.min(1, ratio * 1.35));
    }
  };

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
      x: 0,
      y: 0,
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
      setDragAxis(cur.axis);
      if (cur.axis === 'x') {
        stageWidthRef.current = artStageRef.current?.getBoundingClientRect().width ?? 0;
      }
      event.currentTarget.setPointerCapture?.(event.pointerId);
      stopOpeningAnimation();
      clearSettle();
      setDragging(true);
    }
    cur.x = dx;
    cur.y = dy;
    if (cur.axis === 'x') {
      const dir = dx < 0 ? 'next' : 'prev';
      if (swipeRef.current !== dir) {
        swipeRef.current = dir;
        setSwipe(dir);
      }
      applyHorizontalDrag(dx);
    } else if (rootRef.current) {
      rootRef.current.style.transform = `translate3d(0, ${Math.max(0, dy)}px, 0)`;
    }
  };

  const finishPanelDrag = (event: ReactPointerEvent<HTMLDivElement>) => {
    const cur = dragRef.current;
    if (!cur || cur.pointerId !== event.pointerId) return;
    dragRef.current = null;
    const dx = event.clientX - cur.startX;
    const dy = event.clientY - cur.startY;
    if (cur.axis === 'x') {
      if (Math.abs(dx) >= STEP_DRAG_PX) {
        const dir = dx < 0 ? 'next' : 'prev';
        const width =
          stageWidthRef.current || artStageRef.current?.getBoundingClientRect().width || 280;
        const ratio = Math.min(1, Math.abs(dx) / width);
        const incomingRaw = dir === 'next' ? nextCoverRaw : prevCoverRaw;
        startSettle({
          swipe: dir,
          dx,
          width,
          ratio,
          outgoingCover: cover,
          incomingCover: imageProxyUrl(incomingRaw, 't500x500'),
          outgoingUrn: urn,
        });
        setDragging(false);
        setSwipe(null);
        resetDragStyles();
        void rpc(dir === 'next' ? 'player.next' : 'player.prev').catch(() => {});
        return;
      }
      setDragging(false);
      setSwipe(null);
      resetDragStyles();
      return;
    }
    if (cur.axis === 'y' && dy >= DISMISS_DRAG_PX) {
      resetDragStyles();
      beginClose();
      return;
    }
    setDragging(false);
    setSwipe(null);
    resetDragStyles();
  };

  const cancelPanelDrag = (event: ReactPointerEvent<HTMLDivElement>) => {
    const cur = dragRef.current;
    if (!cur || cur.pointerId !== event.pointerId) return;
    dragRef.current = null;
    setDragging(false);
    setSwipe(null);
    resetDragStyles();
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
  const nextCover = imageProxyUrl(nextCoverRaw, 't500x500');
  const prevCover = imageProxyUrl(prevCoverRaw, 't500x500');
  const trackTo = view?.is_local ? '/offline' : urn ? `/track/${encodeURIComponent(urn)}` : null;
  const artistTo = view?.primary_artist_id
    ? `/artist/${encodeURIComponent(view.primary_artist_id)}`
    : view?.user_urn
      ? `/user/${encodeURIComponent(view.user_urn)}`
      : null;
  const renderX = dragging ? dragXRef.current : 0;
  const stageWidth = stageWidthRef.current;
  const dragRatio =
    renderX !== 0 && stageWidth > 0 ? Math.min(1, Math.abs(renderX) / stageWidth) : 0;
  const currentScale = 1 - 0.18 * dragRatio;
  const currentOpacity = 1 - 0.12 * dragRatio;
  const adjacentScale = 0.68 + 0.32 * dragRatio;
  const adjacentOpacity = Math.min(1, dragRatio * 1.35);
  const settleSlotStyles = artSettleStyles(artSettle);
  const slotCovers: Array<string | null> = [null, null, null];
  if (artSettle) {
    const incomingIdx = artSettle.swipe === 'next' ? nextIdx : prevIdx;
    const otherIdx = artSettle.swipe === 'next' ? prevIdx : nextIdx;
    slotCovers[curIdx] = artSettle.outgoingCover;
    slotCovers[incomingIdx] = artSettle.incomingCover;
    slotCovers[otherIdx] = artSettle.swipe === 'next' ? nextCover : prevCover;
  } else {
    slotCovers[curIdx] = resolvedCover;
    slotCovers[nextIdx] = nextCover;
    slotCovers[prevIdx] = prevCover;
  }

  return createPortal(
    <div
      ref={setRoot}
      data-ui="mobile-now-playing"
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
            <DeckScene canvas={sceneOn} maxLongSide={220} minFrameMs={33} />
            <div
              ref={artStageRef}
              className={
                artSettle
                  ? artSettle.moved
                    ? 'mnp-art-stage is-settling'
                    : 'mnp-art-stage is-settling is-settle-start'
                  : rotating
                    ? 'mnp-art-stage is-settling is-settle-start'
                    : 'mnp-art-stage'
              }
              style={
                !artSettle && renderX !== 0
                  ? { transform: `translate3d(${renderX}px, 0, 0)` }
                  : undefined
              }
            >
              {[0, 1, 2].map((i) => {
                const isCurrent = i === curIdx;
                const incomingIdx =
                  artSettle && artSettle.swipe === 'next' ? nextIdx : artSettle ? prevIdx : -1;
                const isIncoming = Boolean(artSettle && i === incomingIdx);
                const role = isCurrent ? null : i === nextIdx ? 'next' : 'prev';
                let className = 'mnp-art-frame';
                if (role) {
                  className += ` mnp-art-adjacent is-${role}`;
                  if (artSettle ? isIncoming : swipe === role) {
                    className += ' is-active';
                  }
                }
                let style: CSSProperties | undefined;
                if (artSettle) {
                  if (isCurrent) {
                    style = {
                      transform: settleSlotStyles.outTransform,
                      opacity: settleSlotStyles.outOpacity,
                    };
                  } else if (isIncoming) {
                    style = {
                      transform: settleSlotStyles.inTransform,
                      opacity: settleSlotStyles.inOpacity,
                    };
                  }
                } else if (!artSettle && renderX !== 0) {
                  if (isCurrent) {
                    style = {
                      transform: `scale(${currentScale})`,
                      opacity: currentOpacity,
                    };
                  } else if (swipe === role) {
                    style = {
                      transform: `${adjacentShift(role === 'next' ? 1 : -1)} scale(${adjacentScale})`,
                      opacity: adjacentOpacity,
                    };
                  }
                }
                return (
                  <div
                    key={`slot-${i}`}
                    ref={(el) => {
                      slotRefs.current[i] = el;
                    }}
                    className={className}
                    style={style}
                  >
                    <ArtImage cover={slotCovers[i] ?? null} />
                  </div>
                );
              })}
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
