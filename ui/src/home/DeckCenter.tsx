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
import { useT } from '../i18n';
import { openTrackMenu } from '../menu/openMenu';
import { requestOpenMobilePlayer } from '../player/mobileOpen';
import { PlayerZone } from '../player/PlayerZones';
import { artSettleStyles, useArtworkSettle } from '../player/useArtworkSettle';
import { useQueueNeighborCovers } from '../player/useQueueNeighborCovers';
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

function sameTitle(a: TitleInfo, b: TitleInfo): boolean {
  return a.urn === b.urn && a.title === b.title;
}

export const DeckFrame = memo(function DeckFrame({ children }: { children: ReactNode }) {
  const t = useT();
  const opacity = useSlice('settings.desktop', (s) => s?.deck_cover_opacity ?? 1);

  return (
    <div data-ui="deck-frame" className="dk-frame">
      <DeckScene pauseForMobilePlayer />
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
  const { next: nextCoverRaw, prev: prevCoverRaw } = useQueueNeighborCovers();
  const src = imageProxyUrl(info.coverRaw, 't500x500');
  const fallbackSrc = imageProxyUrl(info.coverRaw, 't300x300', IMAGE_FALLBACK_UPSTREAM);
  const swipeRef = useRef<{ id: number; x: number; y: number; active: boolean } | null>(null);
  const stageRef = useRef<HTMLDivElement | null>(null);
  const stageWidthRef = useRef(0);
  const swipedRef = useRef(false);
  const [drag, setDrag] = useState({ x: 0, dragging: false });
  const { settle: artSettle, startSettle, clearSettle } = useArtworkSettle(info.urn);

  useEffect(() => {
    setDrag({ x: 0, dragging: false });
  }, [info.urn, info.coverRaw]);

  const onCoverDown = (event: ReactPointerEvent<HTMLButtonElement>) => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    clearSettle();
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
      stageWidthRef.current = stageRef.current?.getBoundingClientRect().width ?? 0;
      event.currentTarget.setPointerCapture?.(event.pointerId);
    }
    if (swipe.active) setDrag({ x: dx, dragging: true });
  };

  const finishCoverSwipe = (event: ReactPointerEvent<HTMLButtonElement>, cancelled = false) => {
    const start = swipeRef.current;
    if (!start || start.id !== event.pointerId) return;
    swipeRef.current = null;
    if (event.currentTarget.hasPointerCapture?.(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    if (cancelled || !start.active) {
      setDrag({ x: 0, dragging: false });
      return;
    }
    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    if (Math.abs(dx) < 48 || Math.abs(dx) <= Math.abs(dy)) {
      setDrag({ x: 0, dragging: false });
      return;
    }
    swipedRef.current = true;
    const swipe = dx < 0 ? 'next' : 'prev';
    const width = stageWidthRef.current || stageRef.current?.getBoundingClientRect().width || 280;
    const ratio = Math.min(1, Math.abs(dx) / width);
    const incomingRaw = swipe === 'next' ? nextCoverRaw : prevCoverRaw;
    startSettle({
      swipe,
      dx,
      width,
      ratio,
      outgoingCover: src,
      incomingCover: imageProxyUrl(incomingRaw, 't500x500'),
      outgoingUrn: info.urn,
    });
    setDrag({ x: 0, dragging: false });
    void rpc(swipe === 'next' ? 'player.next' : 'player.prev').catch(() => {});
  };

  const adjacentRaw = drag.x < 0 ? nextCoverRaw : drag.x > 0 ? prevCoverRaw : null;
  const adjacentSrc = imageProxyUrl(adjacentRaw, 't500x500');
  const adjacentFallbackSrc = imageProxyUrl(adjacentRaw, 't300x300', IMAGE_FALLBACK_UPSTREAM);
  const stageWidth = drag.dragging ? stageWidthRef.current : 0;
  const dragRatio = drag.x !== 0 && stageWidth > 0 ? Math.min(1, Math.abs(drag.x) / stageWidth) : 0;
  const currentScale = 1 - 0.18 * dragRatio;
  const currentOpacity = 1 - 0.12 * dragRatio;
  const adjacentScale = 0.68 + 0.32 * dragRatio;
  const adjacentOpacity = Math.min(1, dragRatio * 1.35);
  const {
    outTransform: settleOutTransform,
    outOpacity: settleOutOpacity,
    inTransform: settleInTransform,
    inOpacity: settleInOpacity,
  } = artSettleStyles(artSettle);

  return (
    <DeckFrame>
      <div
        ref={stageRef}
        className={
          artSettle
            ? 'dk-cover-stage is-settling'
            : drag.dragging
              ? 'dk-cover-stage is-dragging'
              : 'dk-cover-stage'
        }
        style={
          !artSettle && drag.x !== 0 ? { transform: `translate3d(${drag.x}px, 0, 0)` } : undefined
        }
      >
        <button
          key={`${info.urn ?? 'none'}:${info.coverRaw ?? ''}`}
          type="button"
          data-ui="deck-cover"
          onContextMenu={(e) => info.urn && openTrackMenu(e, { urn: info.urn, surface: 'player' })}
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
          className="dk-cover"
          style={
            artSettle
              ? { visibility: 'hidden' }
              : drag.x !== 0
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
        {!artSettle && adjacentSrc && (
          <div
            key="dk-cover-adjacent"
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
        {artSettle && (
          <>
            <div
              key="dk-cover-settle-out"
              aria-hidden="true"
              className="dk-cover dk-cover-settle"
              style={{ transform: settleOutTransform, opacity: settleOutOpacity }}
            >
              <SafeImg
                src={artSettle.outgoingCover}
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
            <div
              key="dk-cover-settle-in"
              aria-hidden="true"
              className="dk-cover dk-cover-settle"
              style={{ transform: settleInTransform, opacity: settleInOpacity }}
            >
              <SafeImg
                src={artSettle.incomingCover}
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
          </>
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
              onContextMenu={(e) =>
                info.urn && openTrackMenu(e, { urn: info.urn, surface: 'player' })
              }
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
