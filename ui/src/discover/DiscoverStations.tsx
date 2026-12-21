import { type KeyboardEvent, memo, useCallback, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { DiscoverStationTab, DiscoverStationTrack } from '../core/gen/rpc';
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
  TrackHeartButton,
  TrackRating,
  UserIcon,
  WaveIcon,
} from '../ui';
import { SpotlightAlbumTile, SpotlightArtistTile } from './DiscoverSpotlightTiles';
import './DiscoverStations.css';

const TAB_LABEL: Record<DiscoverStationTab, MessageKey> = {
  fresh_drops: 'discStationFreshDrops',
  same_vibe: 'discStationSameVibe',
  deep_cuts: 'discStationDeepCuts',
  close_worlds: 'discStationCloseWorlds',
  spotlight: 'discStationSpotlight',
};

const TileLikeButton = memo(function TileLikeButton({ urn }: { urn: string }) {
  return (
    <TrackHeartButton
      urn={urn}
      size={12}
      className="st-act-btn"
      likedClassName="is-liked"
      superClassName="is-liked is-super"
    />
  );
});

const StationTrackTile = memo(function StationTrackTile({
  tab,
  track,
  lazy,
}: {
  tab: DiscoverStationTab;
  track: DiscoverStationTrack;
  lazy: boolean;
}) {
  const playState = useSlice('player.now', (n) => (n?.track !== track.urn ? 0 : n.playing ? 2 : 1));
  const cover = imageProxyUrl(track.cover_raw, 't300x300');

  const onPlay = useCallback(() => {
    void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
    if (playState > 0) {
      void rpc('player.toggle').catch(() => {});
      return;
    }
    void rpc('ui.discover_play_station_item', { tab, id: track.urn }).catch(() => {});
  }, [playState, tab, track.urn]);

  const onEnter = useCallback(() => {
    if (!(tab === 'close_worlds' && track.artist_id)) {
      void rpc('ui.hover_track', { urn: track.urn, preview: true, hard: false }).catch(() => {});
    }
  }, [tab, track.artist_id, track.urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
  }, []);

  const artistRoute =
    track.artist_route ??
    (track.artist_id ? `/artist/${encodeURIComponent(track.artist_id)}` : null);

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

  if (tab === 'close_worlds' && track.artist_id) {
    return (
      <div
        role="button"
        tabIndex={0}
        data-ui="track-card"
        className={playState > 0 ? 'st-ar-tile is-playing' : 'st-ar-tile'}
        onClick={onPlay}
        onKeyDown={onKeyDown}
      >
        <span className="st-ar-ava">
          <SafeImg
            data-ui="artwork"
            src={cover}
            alt=""
            decoding="async"
            loading={lazy ? 'lazy' : undefined}
            fallback={<UserIcon size={24} />}
          />
        </span>
        {artistRoute ? (
          <button
            type="button"
            data-ui="artist-name"
            className="st-ar-name st-ar-name--link"
            onClick={(e) => {
              e.stopPropagation();
              navigate(artistRoute);
            }}
          >
            {track.title}
          </button>
        ) : (
          <span className="st-ar-name">{track.title}</span>
        )}
        <span className="st-ar-sub">{track.subtitle}</span>
      </div>
    );
  }

  const cls = ['st-cov-tile', playState > 0 && 'is-playing', playState === 2 && 'is-animating']
    .filter(Boolean)
    .join(' ');

  return (
    <div
      data-ui="track-card"
      data-scheme="dark"
      role="button"
      tabIndex={0}
      className={cls}
      onClick={onPlay}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      onContextMenu={(e) => openTrackMenu(e, { urn: track.urn, surface: 'discover' })}
      onKeyDown={onKeyDown}
    >
      <SafeImg
        data-ui="artwork"
        src={cover}
        alt=""
        decoding="async"
        loading={lazy ? 'lazy' : undefined}
        draggable={false}
        className="st-cov-img"
        fallback={
          <span className="st-cov-fb">
            <MusicNoteIcon size={28} />
          </span>
        }
      />
      <div className="st-cov-scrim" aria-hidden="true" />
      <PreviewRing urn={track.urn} radius={10} />

      <div className="st-cov-top">
        <TrackRating rating={track.rating} hasVideo={track.has_video} onArt />
        <div className="st-cov-acts">
          <TileLikeButton urn={track.urn} />
          <span
            data-ui="play-button"
            className={playState > 0 ? 'st-act-btn is-accent' : 'st-act-btn'}
            aria-hidden="true"
          >
            {playState === 2 ? (
              <span className="at-eq">
                <span />
                <span />
                <span />
              </span>
            ) : playState === 1 ? (
              <PauseIcon size={11} />
            ) : (
              <PlayIcon size={11} />
            )}
          </span>
        </div>
      </div>

      <div className="st-cov-bot">
        <div data-ui="track-title" className="st-cov-title">
          {track.title}
        </div>
        <div className="st-cov-sub">
          {artistRoute && track.subtitle ? (
            <button
              type="button"
              data-ui="artist-name"
              className="st-cov-sub__link"
              onClick={(e) => {
                e.stopPropagation();
                navigate(artistRoute);
              }}
            >
              {track.subtitle}
            </button>
          ) : (
            track.subtitle
          )}
          {track.duration_ms > 0 ? ` · ${formatTime(track.duration_ms / 1000)}` : ''}
        </div>
      </div>
    </div>
  );
});

export const DiscoverStations = memo(function DiscoverStations() {
  const t = useT();
  const data = useSlice('ui.discover_stations', (v) => v);
  const tabRefs = useRef<(HTMLButtonElement | null)[]>([]);

  const onSelectTab = useCallback((tab: DiscoverStationTab) => {
    void rpc('ui.discover_set_station_tab', { tab }).catch(() => {});
  }, []);

  if (!data) return null;

  const tabs = data.tabs;
  const onTabKey = (e: React.KeyboardEvent, idx: number) => {
    if (tabs.length === 0) return;
    let next = idx;
    if (e.key === 'ArrowRight') next = (idx + 1) % tabs.length;
    else if (e.key === 'ArrowLeft') next = (idx - 1 + tabs.length) % tabs.length;
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = tabs.length - 1;
    else return;
    e.preventDefault();
    const target = tabs[next];
    if (target) {
      onSelectTab(target);
      tabRefs.current[next]?.focus();
    }
  };

  const isSpotlight = data.active_tab === 'spotlight';

  return (
    <section data-ui="discover-stations" className="at-stations">
      <div className="at-st-head">
        <div className="at-st-pills" role="tablist" aria-label={t('discStationsLabel')}>
          {tabs.map((tab, i) => (
            <button
              key={tab}
              ref={(el) => {
                tabRefs.current[i] = el;
              }}
              type="button"
              data-ui="tab"
              role="tab"
              aria-selected={data.active_tab === tab}
              tabIndex={data.active_tab === tab ? 0 : -1}
              className="at-st-pill"
              onClick={() => onSelectTab(tab)}
              onKeyDown={(e) => onTabKey(e, i)}
            >
              {t(TAB_LABEL[tab])}
            </button>
          ))}
        </div>
      </div>

      {data.loading ? (
        <div data-ui="shelf" className={isSpotlight ? 'st-grid is-spot' : 'st-grid'}>
          {Array.from({ length: 6 }, (_, i) => (
            <Skeleton key={i} height={isSpotlight ? 232 : 164} radius={18} />
          ))}
        </div>
      ) : data.error && data.tracks.length === 0 && data.spotlight.length === 0 ? (
        <Empty
          icon={<WaveIcon size={22} />}
          title={t('homeLoadFailed')}
          actionLabel={t('retry')}
          onAction={() => void rpc('ui.discover_retry', { scope: 'stations' }).catch(() => {})}
        />
      ) : isSpotlight ? (
        <div data-ui="shelf" className="st-grid is-spot">
          {data.spotlight
            .slice(0, 6)
            .map((item, idx) =>
              item.kind === 'album' ? (
                <SpotlightAlbumTile
                  key={`al-${item.album.id}`}
                  album={item.album}
                  lazy={idx >= 4}
                />
              ) : (
                <SpotlightArtistTile
                  key={`ar-${item.artist.id}`}
                  artist={item.artist}
                  lazy={idx >= 4}
                />
              ),
            )}
        </div>
      ) : (
        <div data-ui="shelf" className="st-grid">
          {data.tracks.slice(0, 6).map((tr, idx) => (
            <StationTrackTile key={tr.urn} tab={data.active_tab} track={tr} lazy={idx >= 6} />
          ))}
        </div>
      )}
    </section>
  );
});
