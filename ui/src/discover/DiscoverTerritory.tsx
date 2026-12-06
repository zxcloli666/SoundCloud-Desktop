import { type CSSProperties, memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { DiscoverEnergyBand, DiscoverTerritoryTrack } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  ChevronRightIcon,
  Empty,
  formatCount,
  formatTime,
  imageProxyUrl,
  LockIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  Skeleton,
  TrackRating,
  UserIcon,
} from '../ui';
import './DiscoverTerritory.css';

const BAND_LABEL: Record<DiscoverEnergyBand, MessageKey> = {
  calm: 'discEnergyCalm',
  mid: 'discEnergyMid',
  drive: 'discEnergyDrive',
};

const TerritoryRow = memo(function TerritoryRow({ item }: { item: DiscoverTerritoryTrack }) {
  const playState = useSlice('player.now', (n) => (n?.track !== item.urn ? 0 : n.playing ? 2 : 1));
  const cover = imageProxyUrl(item.coverRaw, 't200x200');

  const onPlay = useCallback(() => {
    if (item.locked) return;
    if (playState > 0) {
      void rpc('player.toggle').catch(() => {});
      return;
    }
    void rpc('ui.discover_play_territory', { urn: item.urn }).catch(() => {});
  }, [item.locked, item.urn, playState]);

  const cls = [
    'at-trow',
    playState > 0 && 'is-playing',
    playState === 2 && 'is-animating',
    item.locked && 'is-locked',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <button
      type="button"
      data-ui="track-row"
      className={cls}
      disabled={item.locked}
      onClick={onPlay}
    >
      <span className="at-trow-art">
        {cover ? (
          <img data-ui="artwork" src={cover} alt="" decoding="async" />
        ) : (
          <span className="at-trow-fb">
            <MusicNoteIcon size={14} />
          </span>
        )}
        <span data-scheme="dark" className="at-trow-ov" aria-hidden="true">
          {item.locked ? (
            <LockIcon size={12} />
          ) : playState === 2 ? (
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
        <span data-ui="artist-name" className="at-trow-s">
          {item.artist}
        </span>
      </span>

      <span className="at-trow-end">
        <TrackRating rating={item.rating} hasVideo={item.hasVideo} />
        <span className="at-trow-d">{formatTime(item.durationMs / 1000)}</span>
      </span>
    </button>
  );
});

const FeaturedPin = memo(function FeaturedPin() {
  const t = useT();
  const data = useSlice('ui.discover_featured', (v) => v);
  const item = data?.item;
  const activeUrn = item?.kind === 'track' ? item.urn : null;
  const playState = useSlice('player.now', (n) =>
    !activeUrn || n?.track !== activeUrn ? 0 : n.playing ? 2 : 1,
  );

  const onAction = useCallback(() => {
    if (!item) return;
    if (item.kind === 'user') {
      navigate(`/user/${encodeURIComponent(item.urn)}`);
      return;
    }
    if (item.kind === 'track' && item.locked) return;
    if (playState > 0) {
      void rpc('player.toggle').catch(() => {});
      return;
    }
    void rpc('ui.discover_play_featured').catch(() => {});
  }, [item, playState]);

  if (data?.loading) {
    return (
      <div data-ui="discover-featured" className="at-feat-pin is-loading">
        <Skeleton width={50} height={50} radius={10} />
        <div className="at-feat-copy">
          <Skeleton width={68} height={9} radius={999} />
          <Skeleton width="78%" height={13} radius={999} />
          <Skeleton width="52%" height={10} radius={999} />
        </div>
        <Skeleton width={34} height={34} radius={999} />
      </div>
    );
  }

  if (!item) return null;

  const coverRaw = item.kind === 'user' ? item.avatar_raw : item.cover_raw;
  const cover = imageProxyUrl(coverRaw, 't200x200');
  const title = item.kind === 'user' ? item.username : item.title;
  const subParts: string[] = [];
  if (item.kind === 'track') {
    if (item.artist) subParts.push(item.artist);
    if (item.plays > 0) subParts.push(formatCount(item.plays));
  } else if (item.kind === 'playlist') {
    if (item.author) subParts.push(item.author);
    if (item.track_count > 0) subParts.push(t('discTracksCount', { count: item.track_count }));
  } else if (item.followers != null) {
    subParts.push(`${formatCount(item.followers)} ${t('discFollowers')}`);
  }

  return (
    <div
      data-ui="discover-featured"
      role="button"
      tabIndex={0}
      className="at-feat-pin"
      onClick={onAction}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          onAction();
        }
      }}
    >
      <span className="at-feat-art">
        {cover ? (
          <img data-ui="artwork" src={cover} alt="" decoding="async" />
        ) : item.kind === 'user' ? (
          <UserIcon size={20} />
        ) : (
          <MusicNoteIcon size={20} />
        )}
      </span>
      <span className="at-feat-copy">
        <span className="at-feat-kicker">{t('discFeaturedKicker')}</span>
        <span className="at-feat-name">{title}</span>
        {subParts.length > 0 && <span className="at-feat-by">{subParts.join(' · ')}</span>}
      </span>
      <button
        type="button"
        data-ui="play-button"
        className="at-feat-play"
        aria-label={title}
        onClick={(e) => {
          e.stopPropagation();
          onAction();
        }}
      >
        {item.kind === 'user' ? (
          <ChevronRightIcon size={14} />
        ) : playState === 2 ? (
          <PauseIcon size={13} />
        ) : (
          <PlayIcon size={13} />
        )}
      </button>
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

  const bandKey = data ? BAND_LABEL[data.energyBand] : 'discEnergyMid';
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
            disabled={!data?.canPlay}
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
