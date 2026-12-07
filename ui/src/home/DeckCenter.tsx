import { memo, type ReactNode, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { TrackRating as RatingData } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import { CoverFade, imageProxyUrl, Marquee, MusicNoteIcon, PlayIcon, TrackRating } from '../ui';
import { DeckScene } from './scene/DeckScene';
import './DeckCenter.css';

type HeadingInfo = {
  artist: string;
  artistHref: string | null;
};

type CoverInfo = {
  title: string;
  coverRaw: string | null;
};

type TitleInfo = {
  urn: string | null;
  title: string;
  quality: string | null;
  rating: RatingData | null;
  hasVideo: boolean;
};

function sameHeading(a: HeadingInfo, b: HeadingInfo): boolean {
  return a.artist === b.artist && a.artistHref === b.artistHref;
}

function sameCover(a: CoverInfo, b: CoverInfo): boolean {
  return a.title === b.title && a.coverRaw === b.coverRaw;
}

function sameTitle(a: TitleInfo, b: TitleInfo): boolean {
  return (
    a.urn === b.urn &&
    a.title === b.title &&
    a.quality === b.quality &&
    a.hasVideo === b.hasVideo &&
    a.rating?.tier === b.rating?.tier &&
    a.rating?.quality === b.rating?.quality
  );
}

export const DeckFrame = memo(function DeckFrame({ children }: { children: ReactNode }) {
  const t = useT();
  const opacity = useSlice('settings.desktop', (s) => s?.deckCoverOpacity ?? 1);

  return (
    <div data-ui="deck-frame" className="dk-frame">
      <DeckScene />
      <div className="dk-frame__inner" style={{ opacity }}>
        {children}
      </div>
      <CoverFade
        value={opacity}
        onChange={(v) =>
          void rpc('settings.desktop_patch', { deckCoverOpacity: v }).catch(() => {})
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
      artistHref: v?.primaryArtistId
        ? `/artist/${encodeURIComponent(v.primaryArtistId)}`
        : v?.userUrn
          ? `/user/${encodeURIComponent(v.userUrn)}`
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
  const info = useSlice(
    'ui.player_track',
    (v): CoverInfo => ({
      title: v?.title ?? '',
      coverRaw: v?.coverRaw ?? null,
    }),
    sameCover,
  );
  const src = imageProxyUrl(info.coverRaw, 't500x500');
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  const failed = failedSrc === src;

  return (
    <DeckFrame>
      <button
        type="button"
        data-ui="deck-cover"
        aria-label={info.title || t('lyrics')}
        onClick={() =>
          void rpc('ui.lyrics_open_panel', { tab: null, rightPanelOpen: false }).catch(() => {})
        }
        className="dk-cover"
      >
        {src && !failed ? (
          <img
            key={src}
            src={src}
            alt=""
            draggable={false}
            onError={() => setFailedSrc(src)}
            className="dk-cover__img"
          />
        ) : (
          <span className="dk-cover__fb" aria-hidden="true">
            <MusicNoteIcon size={52} />
          </span>
        )}
      </button>
    </DeckFrame>
  );
});

export const DeckTitle = memo(function DeckTitle() {
  const t = useT();
  const info = useSlice(
    'ui.player_track',
    (v): TitleInfo => ({
      urn: v?.urn ?? null,
      title: v?.title ?? '',
      quality: v?.quality ?? null,
      rating: v?.rating ?? null,
      hasVideo: v?.hasVideo ?? false,
    }),
    sameTitle,
  );
  const title = info.title.trim() || t('homeIdleTitle');
  const showBadge = Boolean(info.urn && (info.quality || info.rating || info.hasVideo));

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
      {showBadge && (
        <div data-ui="player-zone" data-zone="title" className="dk-title-zone">
          <div data-ui="player-quality" className="dk-quality">
            {info.quality && <span>{info.quality.toUpperCase()}</span>}
            <TrackRating rating={info.rating} hasVideo={info.hasVideo} dataUi="player-rating" />
          </div>
        </div>
      )}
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
      {src && <img src={src} alt="" draggable={false} className="dk-mosaic__img" />}
    </span>
  );
});

const EMPTY_URNS: string[] = [];

export const DeckIdle = memo(function DeckIdle() {
  const t = useT();
  const mosaicUrns = useSlice('ui.home_wave', (w) => w?.mosaicUrns ?? EMPTY_URNS);
  const canPlay = useSlice('ui.home_wave', (w) => w?.canPlay ?? false);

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
