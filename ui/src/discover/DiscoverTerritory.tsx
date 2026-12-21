import { type CSSProperties, type KeyboardEvent, memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { DiscoverEnergyBand, DiscoverTerritoryTrack } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import {
  Empty,
  formatTime,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  PreviewRing,
  SafeImg,
  Skeleton,
  TrackRating,
} from '../ui';
import { FeaturedPin } from './DiscoverFeaturedPin';
import './DiscoverTerritory.css';

const BAND_LABEL: Record<DiscoverEnergyBand, MessageKey> = {
  calm: 'discEnergyCalm',
  mid: 'discEnergyMid',
  drive: 'discEnergyDrive',
};

const TerritoryRow = memo(function TerritoryRow({ item }: { item: DiscoverTerritoryTrack }) {
  const playState = useSlice('player.now', (n) => (n?.track !== item.urn ? 0 : n.playing ? 2 : 1));
  const cover = imageProxyUrl(item.cover_raw, 't200x200');

  const onPlay = useCallback(() => {
    void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
    if (playState > 0) {
      void rpc('player.toggle').catch(() => {});
      return;
    }
    void rpc('ui.discover_play_territory', { urn: item.urn }).catch(() => {});
  }, [item.urn, playState]);

  const onEnter = useCallback(() => {
    void rpc('ui.hover_track', { urn: item.urn, preview: true, hard: false }).catch(() => {});
  }, [item.urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
  }, []);

  const cls = ['at-trow', playState > 0 && 'is-playing', playState === 2 && 'is-animating']
    .filter(Boolean)
    .join(' ');

  const onKeyDown = useCallback(
    (e: KeyboardEvent<HTMLDivElement>) => {
      if (e.target !== e.currentTarget) return;
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        onPlay();
      }
    },
    [onPlay],
  );

  const artistRoute =
    item.artist_route ?? (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);

  return (
    <div
      role="button"
      tabIndex={0}
      data-ui="track-row"
      className={cls}
      onClick={onPlay}
      onKeyDown={onKeyDown}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'discover' })}
    >
      <span className="at-trow-art">
        <SafeImg
          data-ui="artwork"
          src={cover}
          alt=""
          decoding="async"
          fallback={
            <span className="at-trow-fb">
              <MusicNoteIcon size={14} />
            </span>
          }
        />
        <PreviewRing urn={item.urn} radius={10} />
        <span data-scheme="dark" className="at-trow-ov" aria-hidden="true">
          {playState === 2 ? (
            <span className="at-eq">
              <span />
              <span />
              <span />
            </span>
          ) : playState === 1 ? (
            <PauseIcon size={12} />
          ) : (
            <PlayIcon size={12} />
          )}
        </span>
      </span>

      <span className="at-trow-copy">
        <span data-ui="track-title" className="at-trow-t">
          {item.title}
        </span>
        {artistRoute ? (
          <button
            type="button"
            data-ui="artist-name"
            className="at-trow-s at-trow-s--link"
            onClick={(e) => {
              e.stopPropagation();
              navigate(artistRoute);
            }}
          >
            {item.artist}
          </button>
        ) : (
          <span data-ui="artist-name" className="at-trow-s">
            {item.artist}
          </span>
        )}
      </span>

      <span className="at-trow-end">
        <TrackRating rating={item.rating} hasVideo={item.has_video} />
        <span className="at-trow-d">{formatTime(item.duration_ms / 1000)}</span>
      </span>
    </div>
  );
});

export const DiscoverTerritory = memo(function DiscoverTerritory() {
  const t = useT();
  const data = useSlice('ui.discover_territory', (v) => v);

  const onPlayAll = useCallback(() => {
    void rpc('ui.discover_play_territory', {}).catch(() => {});
  }, []);

  const style = {
    '--terr-col': data?.color ?? '#5eead4',
  } as CSSProperties;

  const bandKey = data ? BAND_LABEL[data.energy_band] : 'discEnergyMid';
  const energyText = data ? `${data.energy.toFixed(2)} · ${t(bandKey)}` : '';

  return (
    <div className="at-deck-right">
      <section data-ui="discover-territory" className="at-terr" style={style}>
        <div className="at-terr-head">
          <div className="at-terr-id">
            <span className="at-terr-dot" aria-hidden="true" />
            <h2 className="at-terr-name">{data?.label || t('discAtlasTitle')}</h2>
            {energyText && <span className="at-terr-meter">{energyText}</span>}
          </div>
          <button
            type="button"
            data-ui="play-button"
            className="at-terr-play"
            disabled={!data?.can_play}
            onClick={onPlayAll}
          >
            <PlayIcon size={10} />
            <span>{t('discPlay')}</span>
          </button>
        </div>

        <div className="at-tlist">
          {!data || data.loading ? (
            Array.from({ length: 4 }, (_, i) => (
              <div key={i} className="at-trow is-skel" aria-busy="true">
                <Skeleton width={34} height={34} radius={7} />
                <span className="at-trow-copy">
                  <Skeleton width="68%" height={11} radius={999} />
                  <Skeleton width="44%" height={9} radius={999} />
                </span>
                <Skeleton width={28} height={9} radius={999} />
              </div>
            ))
          ) : data.error && data.items.length === 0 ? (
            <Empty
              icon={<MusicNoteIcon size={20} />}
              title={t('homeLoadFailed')}
              actionLabel={t('retry')}
              onAction={() => void rpc('ui.discover_retry', { scope: 'territory' }).catch(() => {})}
            />
          ) : (
            data.items.map((item) => <TerritoryRow key={item.urn} item={item} />)
          )}
        </div>
      </section>

      <FeaturedPin />
    </div>
  );
});
