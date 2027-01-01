import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { Link, navigate } from '../router';
import {
  AudioLinesIcon,
  CheckIcon,
  ChevronRightIcon,
  formatRelativeAge,
  imageProxyUrl,
  ListPlusIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  RefreshIcon,
  SafeImg,
  Skeleton,
  SparklesIcon,
  TrackRating,
  TrackRow,
} from '../ui';
import { RowLikeLeaf } from './LibraryCards';
import { ReleaseAlbumCard } from './ReleaseAlbumCard';
import './FreshDrops.css';

const FreshLead = memo(function FreshLead({ item }: { item: LibraryTrackItem }) {
  const t = useT();
  const active = useSlice('player.now', (n) => n?.track === item.urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.urn));
  const cover = imageProxyUrl(item.cover_raw, 't500x500');
  const when = formatRelativeAge(item.age);

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', { source: 'fresh', urn: item.urn }).catch(() => {});
  }, [item.urn]);

  return (
    <div
      className={active ? 'lib-fresh-lead is-active' : 'lib-fresh-lead'}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'library' })}
    >
      <button type="button" onClick={onPlay} className="lib-fresh-lead__art" data-ui="artwork">
        <SafeImg
          src={cover}
          alt=""
          decoding="async"
          className="lib-fresh-lead__img"
          fallback={
            <span className="lib-fresh-lead__fallback" aria-hidden="true">
              <MusicNoteIcon size={26} />
            </span>
          }
        />
        <span
          data-scheme="dark"
          className={playing ? 'lib-fresh-lead__ov is-playing' : 'lib-fresh-lead__ov'}
        >
          <span className="lib-fresh-lead__btn">
            {playing ? <PauseIcon size={16} /> : <PlayIcon size={16} />}
          </span>
        </span>
      </button>

      <div className="lib-fresh-lead__info">
        <div className="lib-fresh-lead__meta">
          <span className={item.heard ? 'lib-fresh-pill is-heard' : 'lib-fresh-pill'}>
            {item.heard ? t('homeReleaseHeard') : t('libFreshNew')}
          </span>
          {when && <span className="lib-fresh-age">{when}</span>}
          <TrackRating rating={item.rating} hasVideo={item.has_video} />
        </div>
        <button
          type="button"
          data-ui="track-title"
          onClick={() => navigate(`/track/${encodeURIComponent(item.urn)}`)}
          className="lib-fresh-lead__title"
        >
          {item.title}
        </button>
        <button
          type="button"
          data-ui="artist-name"
          onClick={() => {
            const route =
              item.artist_route ??
              (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);
            if (route) navigate(route);
          }}
          className="lib-fresh-lead__artist"
        >
          {item.artist}
        </button>
      </div>

      <RowLikeLeaf urn={item.urn} />
    </div>
  );
});

export const FreshDropRow = memo(function FreshDropRow({ item }: { item: LibraryTrackItem }) {
  const active = useSlice('player.now', (n) => n?.track === item.urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.urn));
  const cover = imageProxyUrl(item.cover_raw, 't200x200');
  const when = formatRelativeAge(item.age);

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', { source: 'fresh', urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const artistRoute =
    item.artist_route ?? (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);

  const onOpenArtist = useCallback(() => {
    if (artistRoute) navigate(artistRoute);
  }, [artistRoute]);

  return (
    <div className={item.heard && !active ? 'lib-fresh-row is-heard' : 'lib-fresh-row'}>
      <TrackRow
        urn={item.urn}
        cover={cover}
        title={item.title}
        subtitle={item.artist}
        active={active}
        playing={playing}
        onPlay={onPlay}
        onSubtitleClick={artistRoute ? onOpenArtist : undefined}
        onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'library' })}
        badge={<TrackRating rating={item.rating} hasVideo={item.has_video} />}
        trailing={
          <span className="lib-fresh-row__trail">
            {when && <span className="lib-fresh-age">{when}</span>}
          </span>
        }
      />
      <RowLikeLeaf urn={item.urn} />
    </div>
  );
});

export const FreshDrops = memo(function FreshDrops() {
  const t = useT();
  const fresh = useSlice('ui.library_hub', (h) => h?.fresh);
  const [queued, setQueued] = useState(false);

  const onRefresh = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'fresh' }).catch(() => {});
  }, []);

  const onPlayAll = useCallback(() => {
    void rpc('ui.library_play_all', { source: 'fresh', shuffle: false }).catch(() => {});
  }, []);

  const onQueue = useCallback(() => {
    void rpc('ui.library_queue_fresh').catch(() => {});
    setQueued(true);
    window.setTimeout(() => setQueued(false), 2200);
  }, []);

  const items = fresh?.items ?? [];
  const lead = items[0];
  const rest = items.slice(1, 7);

  return (
    <section className="lib-fresh">
      <div className="lib-fresh__head">
        <span className="lib-fresh__icon" aria-hidden="true">
          <SparklesIcon size={16} />
        </span>
        <h2 className="lib-fresh__title">{t('libFreshTitle')}</h2>
        {(fresh?.unheard ?? 0) > 0 && <span className="lib-fresh__count">{fresh?.unheard}</span>}
        <button
          type="button"
          disabled={fresh?.fetching}
          onClick={onRefresh}
          title={t('homeRefresh')}
          aria-label={t('homeRefresh')}
          className="lib-fresh__icon-btn"
        >
          <RefreshIcon size={13} />
        </button>
        <span className="lib-fresh__spacer" />
        {items.length > 0 && (
          <div className="lib-fresh__acts">
            <button type="button" onClick={onPlayAll} className="lib-fresh__play">
              <PlayIcon size={12} />
              <span>{t('homeReleasesPlayAll')}</span>
            </button>
            <button
              type="button"
              onClick={onQueue}
              title={t('homeReleasesAddQueue')}
              aria-label={t('homeReleasesAddQueue')}
              className="lib-fresh__icon-btn"
            >
              {queued ? <CheckIcon size={14} /> : <ListPlusIcon size={14} />}
            </button>
            <Link to="/library/releases" className="lib-fresh__all-link">
              <span>{t('libReleasesShowAll')}</span>
              <ChevronRightIcon size={13} />
            </Link>
          </div>
        )}
      </div>

      {fresh?.loading && items.length === 0 ? (
        <div className="lib-fresh__skel">
          <Skeleton height={132} radius={22} />
        </div>
      ) : items.length === 0 ? (
        <div className="lib-fresh__empty">
          <span className="lib-fresh__empty-ico" aria-hidden="true">
            <AudioLinesIcon size={22} />
          </span>
          <p className="lib-fresh__empty-txt">
            {fresh?.has_followings ? t('libFreshQuiet') : t('libFreshEmpty')}
          </p>
        </div>
      ) : (
        <div className="lib-fresh__body">
          {lead &&
            (lead.kind === 'album' ? (
              <ReleaseAlbumCard album={lead.album} lead />
            ) : (
              <FreshLead item={lead.track} />
            ))}
          {rest.length > 0 && (
            <div className="lib-fresh__list">
              {rest.map((item) =>
                item.kind === 'album' ? (
                  <ReleaseAlbumCard key={item.album.key} album={item.album} />
                ) : (
                  <FreshDropRow key={item.track.urn} item={item.track} />
                ),
              )}
            </div>
          )}
        </div>
      )}
    </section>
  );
});
