import {
  type MouseEventHandler,
  memo,
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  useEffect,
  useRef,
  useState,
} from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import type { QueueListItem, QueueListView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { requestOpenMobilePlayer } from '../player/mobileOpen';
import { PlayerZone } from '../player/PlayerZones';
import { navigate } from '../router';
import { CoverFade, imageProxyUrl, Marquee, MusicNoteIcon, PlayIcon, SafeImg } from '../ui';
import { IMAGE_FALLBACK_UPSTREAM } from '../ui/media';
import { DeckScene } from './scene/DeckScene';
import './DeckCenter.css';

type HeadingInfo = {
  artist: string;
  artistHref: string | null;
};

type CoverInfo = {
  urn: string | null;
  title: string;
  coverRaw: string | null;
};

type TitleInfo = {
  urn: string | null;
  title: string;
};

function sameHeading(a: HeadingInfo, b: HeadingInfo): boolean {
  return a.artist === b.artist && a.artistHref === b.artistHref;
}

function sameCover(a: CoverInfo, b: CoverInfo): boolean {
  return a.urn === b.urn && a.title === b.title && a.coverRaw === b.coverRaw;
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
  return tracks[index + delta]?.cover_raw ?? null;
}

function sameTitle(a: TitleInfo, b: TitleInfo): boolean {
  return a.urn === b.urn && a.title === b.title;
}

export const DeckFrame = memo(function DeckFrame({ children }: { children: ReactNode }) {
  const t = useT();
  const opacity = useSlice('settings.desktop', (s) => s?.deck_cover_opacity ?? 1);

  return (
    <div data-ui="deck-frame" className="dk-frame">
      <DeckScene />
      <div className="dk-frame__inner" style={{ opacity }}>
        {children}
      </div>
      <CoverFade
        value={opacity}
        onChange={(v) =>
          void rpc('settings.desktop_patch', { deck_cover_opacity: v }).catch(() => {})
        }
        label={t('homeCoverOpacity')}
        dataUi="deck-cover-fade"
        className="dk-fade"
      />
    </div>
  );
});

export const DeckHeading = memo(function DeckHeading() {
  const t = useT();
  const playing = useSlice('player.now', (n) => n?.playing ?? false);
  const info = useSlice(
    'ui.player_track',
    (v): HeadingInfo => ({
      artist: v?.artist ?? '',
      artistHref: v?.primary_artist_id
        ? `/artist/${encodeURIComponent(v.primary_artist_id)}`
        : v?.user_urn
          ? `/user/${encodeURIComponent(v.user_urn)}`
          : null,
    }),
    sameHeading,
  );

  return (
    <header className="dk-head">
      <p data-ui="deck-status" className="dk-status">
        {playing ? t('homeNowPlaying') : t('homePaused')}
      </p>
      <h1 data-ui="deck-artist" className="deck-heading dk-artist">
        <Marquee label={info.artist}>
          {info.artistHref ? (
            <button
              type="button"
              className="dk-artist__link"
              onClick={() => navigate(info.artistHref as string)}
            >
              {info.artist}
            </button>
          ) : (
            <span>{info.artist}</span>
          )}
        </Marquee>
      </h1>
    </header>
  );
});

export const DeckCover = memo(function DeckCover() {
  const t = useT();
  const mobile = useMobileUi();
  const info = useSlice(
    'ui.player_track',
    (v): CoverInfo => ({
      urn: v?.urn ?? null,
      title: v?.title ?? '',
      coverRaw: v?.cover_raw ?? null,
    }),
    sameCover,
  );
  const nextCoverRaw = useSlice('ui.queue_list', (list) => neighborCover(list, info.urn, 1));
  const prevFromQueue = useSlice('ui.queue_list', (list) => neighborCover(list, info.urn, -1));
  const prevFromHead = useSlice('ui.queue_head', (head) => head?.prev_cover_raw ?? null);
  const prevCoverRaw = prevFromQueue ?? prevFromHead;
  const src = imageProxyUrl(info.coverRaw, 't500x500');
  const fallbackSrc = imageProxyUrl(info.coverRaw, 't300x300', IMAGE_FALLBACK_UPSTREAM);
  const swipeRef = useRef<{ id: number; x: number; y: number; active: boolean } | null>(null);
  const stageRef = useRef<HTMLDivElement | null>(null);
  const resetTimerRef = useRef<number | null>(null);
  const swipedRef = useRef(false);
  const artStepRef = useRef<-1 | 0 | 1>(0);
  const [drag, setDrag] = useState({ x: 0, dragging: false });

  useEffect(() => {
    setDrag({ x: 0, dragging: false });
    if (resetTimerRef.current !== null) {
      window.clearTimeout(resetTimerRef.current);
      resetTimerRef.current = null;
    }
  }, [info.urn, info.coverRaw]);

  useEffect(
    () => () => {
      if (resetTimerRef.current !== null) window.clearTimeout(resetTimerRef.current);
    },
    [],
  );

  const onCoverDown = (event: ReactPointerEvent<HTMLButtonElement>) => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    if (resetTimerRef.current !== null) {
      window.clearTimeout(resetTimerRef.current);
      resetTimerRef.current = null;
    }
    swipedRef.current = false;
    swipeRef.current = {
      id: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      active: false,
    };
  };

  const onCoverMove = (event: ReactPointerEvent<HTMLButtonElement>) => {
    const swipe = swipeRef.current;
    if (!swipe || swipe.id !== event.pointerId) return;
    const dx = event.clientX - swipe.x;
    const dy = event.clientY - swipe.y;
    if (!swipe.active && Math.abs(dx) > 10 && Math.abs(dx) > Math.abs(dy) * 1.15) {
      swipe.active = true;
      event.currentTarget.setPointerCapture?.(event.pointerId);
    }
    if (swipe.active) setDrag({ x: dx, dragging: true });
  };

  const finishCoverSwipe = (event: ReactPointerEvent<HTMLButtonElement>, cancelled = false) => {
    const swipe = swipeRef.current;
    if (!swipe || swipe.id !== event.pointerId) return;
    swipeRef.current = null;
    if (event.currentTarget.hasPointerCapture?.(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    if (cancelled || !swipe.active) {
      setDrag({ x: 0, dragging: false });
      return;
    }
    const dx = event.clientX - swipe.x;
    const dy = event.clientY - swipe.y;
    if (Math.abs(dx) < 48 || Math.abs(dx) <= Math.abs(dy)) {
      setDrag({ x: 0, dragging: false });
      return;
    }
    swipedRef.current = true;
    artStepRef.current = dx < 0 ? 1 : -1;
    setDrag({ x: dx, dragging: false });
    void rpc(dx < 0 ? 'player.next' : 'player.prev')
      .catch(() => {})
      .finally(() => {
        if (resetTimerRef.current !== null) window.clearTimeout(resetTimerRef.current);
        resetTimerRef.current = window.setTimeout(() => {
          resetTimerRef.current = null;
          setDrag({ x: 0, dragging: false });
        }, 240);
      });
  };

  const adjacentRaw = drag.x < 0 ? nextCoverRaw : drag.x > 0 ? prevCoverRaw : null;
  const adjacentSrc = imageProxyUrl(adjacentRaw, 't500x500');
  const adjacentFallbackSrc = imageProxyUrl(adjacentRaw, 't300x300', IMAGE_FALLBACK_UPSTREAM);
  const stageWidth = stageRef.current?.getBoundingClientRect().width ?? 0;
  const dragRatio = drag.x !== 0 && stageWidth > 0 ? Math.min(1, Math.abs(drag.x) / stageWidth) : 0;
  const currentScale = 1 - 0.18 * dragRatio;
  const currentOpacity = 1 - 0.12 * dragRatio;
  const adjacentScale = 0.68 + 0.32 * dragRatio;
  const adjacentOpacity = Math.min(1, dragRatio * 1.35);
  const artEnter =
    artStepRef.current > 0
      ? 'dk-cover-enter-next'
      : artStepRef.current < 0
        ? 'dk-cover-enter-prev'
        : '';

  return (
    <DeckFrame>
      <div
        ref={stageRef}
        className={drag.dragging ? 'dk-cover-stage is-dragging' : 'dk-cover-stage'}
        style={drag.x !== 0 ? { transform: `translate3d(${drag.x}px, 0, 0)` } : undefined}
      >
        <button
          key={`${info.urn ?? 'none'}:${info.coverRaw ?? ''}`}
          type="button"
          data-ui="deck-cover"
          aria-label={info.title || t('lyrics')}
          onPointerDown={onCoverDown}
          onPointerMove={onCoverMove}
          onPointerUp={(event) => finishCoverSwipe(event)}
          onPointerCancel={(event) => finishCoverSwipe(event, true)}
          onClick={() => {
            if (swipedRef.current) {
              swipedRef.current = false;
              return;
            }
            if (mobile) {
              requestOpenMobilePlayer();
              return;
            }
            void rpc('ui.lyrics_open_panel', { tab: null, right_panel_open: false }).catch(
              () => {},
            );
          }}
          className={artEnter ? `dk-cover ${artEnter}` : 'dk-cover'}
          style={
            drag.x !== 0
              ? { transform: `scale(${currentScale})`, opacity: currentOpacity }
              : undefined
          }
        >
          <SafeImg
            src={src}
            fallbackSrc={fallbackSrc}
            alt=""
            draggable={false}
            className="dk-cover__img"
            fallback={
              <span className="dk-cover__fb" aria-hidden="true">
                <MusicNoteIcon size={52} />
              </span>
            }
          />
        </button>
        {adjacentSrc && (
          <div
            aria-hidden="true"
            className={
              drag.x < 0
                ? 'dk-cover dk-cover--adjacent is-next'
                : 'dk-cover dk-cover--adjacent is-prev'
            }
            style={{ transform: `scale(${adjacentScale})`, opacity: adjacentOpacity }}
          >
            <SafeImg
              src={adjacentSrc}
              fallbackSrc={adjacentFallbackSrc}
              alt=""
              draggable={false}
              className="dk-cover__img"
              fallback={
                <span className="dk-cover__fb" aria-hidden="true">
                  <MusicNoteIcon size={52} />
                </span>
              }
            />
          </div>
        )}
      </div>
    </DeckFrame>
  );
});

export const DeckTitle = memo(function DeckTitle({
  onContextMenu,
}: {
  onContextMenu?: MouseEventHandler;
}) {
  const t = useT();
  const info = useSlice(
    'ui.player_track',
    (v): TitleInfo => ({
      urn: v?.urn ?? null,
      title: v?.title ?? '',
    }),
    sameTitle,
  );
  const title = info.title.trim() || t('homeIdleTitle');

  return (
    <div className="deck-title dk-title-row">
      <h2 data-ui="deck-title" className="dk-title">
        <Marquee label={title}>
          {info.urn ? (
            <button
              type="button"
              className="dk-title__link"
              onClick={() => navigate(`/track/${encodeURIComponent(info.urn as string)}`)}
            >
              {title}
            </button>
          ) : (
            <span>{title}</span>
          )}
        </Marquee>
      </h2>
      <PlayerZone
        surface="deck"
        zone="title"
        className="dk-title-zone"
        onContextMenu={onContextMenu}
      />
    </div>
  );
});

const MosaicTile = memo(function MosaicTile({ urn }: { urn: string | null }) {
  const raw = useSlice((urn ? `track:${urn}` : 'track:') as `track:${string}`, (tr) =>
    urn ? (tr?.artwork_url ?? tr?.user.avatar_url ?? null) : null,
  );
  const src = imageProxyUrl(raw, 't300x300');
  return (
    <span className="dk-mosaic__cell">
      <SafeImg src={src} alt="" draggable={false} className="dk-mosaic__img" />
    </span>
  );
});

const EMPTY_URNS: string[] = [];

export const DeckIdle = memo(function DeckIdle() {
  const t = useT();
  const mosaicUrns = useSlice('ui.home_wave', (w) => w?.mosaic_urns ?? EMPTY_URNS);
  const canPlay = useSlice('ui.home_wave', (w) => w?.can_play ?? false);

  return (
    <div data-ui="deck-idle" className="dk-idle">
      <header className="dk-head">
        <p data-ui="deck-status" className="dk-status">
          {t('homeIdleSub')}
        </p>
        <h1 data-ui="deck-artist" className="deck-heading dk-artist">
          {t('homeIdleTitle')}
        </h1>
      </header>
      <DeckFrame>
        <div aria-hidden="true" data-ui="deck-cover" className="dk-mosaic">
          {[0, 1, 2, 3].map((slot) => (
            <MosaicTile key={slot} urn={mosaicUrns[slot] ?? null} />
          ))}
        </div>
      </DeckFrame>
      <button
        type="button"
        data-ui="deck-start"
        disabled={!canPlay}
        onClick={() => void rpc('ui.home_play_wave').catch(() => {})}
        className="dk-start"
      >
        <span className="dk-start__icon" aria-hidden="true">
          <PlayIcon size={18} />
        </span>
        {t('homePlayWave')}
      </button>
    </div>
  );
});
