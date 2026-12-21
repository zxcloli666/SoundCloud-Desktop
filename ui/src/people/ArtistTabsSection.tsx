import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { CollectionTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import type { SelectionKey } from '../selection';
import {
  CalendarIcon,
  CollectionTrackList,
  CollectionTrackRow,
  Empty,
  formatCount,
  formatDurationLong,
  ListMusicIcon,
  MusicNoteIcon,
  RefreshIcon,
  Skeleton,
} from '../ui';
import { ArtistAboutTab } from './ArtistAboutTab';
import { ArtistAlbumsPanel, ArtistRelatedPanel } from './ArtistCatalogTabs';
import './ArtistTabsSection.css';

const ArtistTracksPanel = memo(function ArtistTracksPanel() {
  const t = useT();
  const sort = useSlice('ui.artist_tabs', (v) => v?.sort ?? 'popular');
  const view = useSlice('ui.artist_tabs', (v) => v?.view ?? 'list');
  const data = useSlice('ui.artist_tracks', (v) => v);

  const onPlayList = useCallback((index: number) => {
    void rpc('ui.artist_play_track', { index, urn: null }).catch(() => {});
  }, []);

  const onHover = useCallback((urn: string | null) => {
    void rpc('ui.artist_hover', { urn }).catch(() => {});
  }, []);

  if (!data) return null;

  if (data.loading) {
    return (
      <div className="art-year-tracks">
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
      </div>
    );
  }

  if (data.error && data.total_count === 0) {
    return (
      <Empty
        icon={<MusicNoteIcon size={22} />}
        title={t('libSyncFailed')}
        hint={data.error}
        actionLabel={t('retry')}
        actionIcon={<RefreshIcon size={14} />}
        onAction={() => void rpc('ui.artist_retry', { scope: 'tracks' }).catch(() => {})}
      />
    );
  }

  if (data.total_count === 0) {
    return (
      <Empty
        icon={<MusicNoteIcon size={22} />}
        title={data.role === 'primary' ? t('artNoTracks') : t('artNoAppearances')}
      />
    );
  }

  const isYears = view === 'years';

  return (
    <div>
      <div className="art-toolbar">
        <div className="art-toolbar__left">
          <div role="radiogroup" className={isYears ? 'art-seg is-disabled' : 'art-seg'}>
            <button
              type="button"
              role="radio"
              aria-checked={sort === 'popular'}
              onClick={() =>
                void rpc('ui.artist_set_tracks_sort', { sort: 'popular' }).catch(() => {})
              }
              className="art-seg__btn"
            >
              {t('artSortPopular')}
            </button>
            <button
              type="button"
              role="radio"
              aria-checked={sort === 'recent'}
              onClick={() =>
                void rpc('ui.artist_set_tracks_sort', { sort: 'recent' }).catch(() => {})
              }
              className="art-seg__btn"
            >
              {t('artSortRecent')}
            </button>
          </div>
          <div role="radiogroup" className="art-seg">
            <button
              type="button"
              role="radio"
              aria-checked={!isYears}
              onClick={() =>
                void rpc('ui.artist_set_tracks_view', { view: 'list' }).catch(() => {})
              }
              className="art-seg__btn"
            >
              <ListMusicIcon size={12} />
              <span>{t('artViewList')}</span>
            </button>
            <button
              type="button"
              role="radio"
              aria-checked={isYears}
              onClick={() =>
                void rpc('ui.artist_set_tracks_view', { view: 'years' }).catch(() => {})
              }
              className="art-seg__btn"
            >
              <CalendarIcon size={12} />
              <span>{t('artViewYears')}</span>
            </button>
          </div>
        </div>
        <span className="art-toolbar__meta">
          {formatCount(data.total_count)} · {formatDurationLong(data.total_duration_ms)}
          {isYears && data.tagged_years > 0 ? ` · ${data.tagged_years}y` : ''}
        </span>
      </div>

      {!isYears ? (
        <CollectionTrackList
          title={data.role === 'primary' ? t('artTracks') : t('artAppearsOn')}
          countLabel={formatCount(data.total_count)}
          tracks={data.available}
          wanted={data.wanted}
          wantedLabel={t('artComingSoon')}
          selectionKey={data.selection_key}
          showAddToPlaylist
          onPlay={onPlayList}
          onHover={onHover}
        />
      ) : (
        <div className="art-timeline">
          {data.year_buckets.map((bucket) => (
            <YearTracksRow
              key={bucket.year ?? 'undated'}
              year={bucket.year}
              durationMs={bucket.duration_ms}
              items={bucket.items}
              selectionKey={data.selection_key}
              onHover={onHover}
            />
          ))}
        </div>
      )}
    </div>
  );
});

const YearTracksRow = memo(function YearTracksRow({
  year,
  durationMs,
  items,
  selectionKey,
  onHover,
}: {
  year: number | null;
  durationMs: number;
  items: ReadonlyArray<CollectionTrackItem>;
  selectionKey?: SelectionKey | null;
  onHover: (urn: string | null) => void;
}) {
  const t = useT();
  const onPlay = useCallback(
    (index: number) => {
      const target = items[index];
      if (!target) return;
      void rpc('ui.artist_play_track', { index, urn: target.urn }).catch(() => {});
    },
    [items],
  );

  return (
    <div className="art-year-row">
      <div className="art-year-mark">
        <span className="art-year-mark__num">{year ?? '∞'}</span>
        <span className="art-year-mark__sub">
          {year != null ? t('artReleaseYear') : t('artUnknownYear')} · {items.length} ·{' '}
          {formatDurationLong(durationMs)}
        </span>
      </div>
      <div className="art-year-tracks">
        {items.map((item, idx) => (
          <CollectionTrackRow
            key={item.key}
            item={item}
            index={idx}
            selectionKey={selectionKey}
            showAddToPlaylist
            onPlay={onPlay}
            onHover={onHover}
          />
        ))}
      </div>
    </div>
  );
});

const ArtistSnippetsPanel = memo(function ArtistSnippetsPanel() {
  const t = useT();
  const data = useSlice('ui.artist_snippets', (v) => v);

  const onPlay = useCallback((index: number) => {
    void rpc('ui.artist_play_track', { index, urn: null }).catch(() => {});
  }, []);

  const onHover = useCallback((urn: string | null) => {
    void rpc('ui.artist_hover', { urn }).catch(() => {});
  }, []);

  const onNearEnd = useCallback(() => {
    if (!data?.more || data.fetching_more) return;
    void rpc('ui.artist_load_more_snippets').catch(() => {});
  }, [data?.fetching_more, data?.more]);

  if (!data) return null;

  if (data.loading) {
    return (
      <div className="art-year-tracks">
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
      </div>
    );
  }

  if (data.error && data.total_count === 0) {
    return (
      <Empty
        icon={<MusicNoteIcon size={22} />}
        title={t('libSyncFailed')}
        hint={data.error}
        actionLabel={t('retry')}
        actionIcon={<RefreshIcon size={14} />}
        onAction={() => void rpc('ui.artist_retry', { scope: 'snippets' }).catch(() => {})}
      />
    );
  }

  if (data.total_count === 0) {
    return <Empty icon={<MusicNoteIcon size={22} />} title={t('artNoSnippets')} />;
  }

  return (
    <div>
      <div className="art-toolbar">
        <div className="art-toolbar__left">
          <div role="radiogroup" className="art-seg">
            <button
              type="button"
              role="radio"
              aria-checked={data.sort === 'popular'}
              onClick={() =>
                void rpc('ui.artist_set_tracks_sort', { sort: 'popular' }).catch(() => {})
              }
              className="art-seg__btn"
            >
              {t('artSortPopular')}
            </button>
            <button
              type="button"
              role="radio"
              aria-checked={data.sort === 'recent'}
              onClick={() =>
                void rpc('ui.artist_set_tracks_sort', { sort: 'recent' }).catch(() => {})
              }
              className="art-seg__btn"
            >
              {t('artSortRecent')}
            </button>
          </div>
        </div>
        <span className="art-toolbar__meta">
          {formatCount(data.total_count)} · {formatDurationLong(data.total_duration_ms)}
        </span>
      </div>

      <CollectionTrackList
        title={t('artSnippets')}
        countLabel={formatCount(data.total_count)}
        tracks={data.tracks}
        selectionKey={data.selection_key}
        showAddToPlaylist
        showReleaseDate
        onPlay={onPlay}
        onHover={onHover}
        onNearEnd={data.more ? onNearEnd : undefined}
        fetchingMore={data.fetching_more}
      />
    </div>
  );
});

const ArtistCoversPanel = memo(function ArtistCoversPanel() {
  const t = useT();
  const covers = useSlice('ui.artist_covers', (v) => v);
  const onPlay = useCallback((index: number) => {
    void rpc('ui.artist_play_track', { index, urn: null }).catch(() => {});
  }, []);
  const onHover = useCallback((urn: string | null) => {
    void rpc('ui.artist_hover', { urn }).catch(() => {});
  }, []);

  if (!covers) return null;
  if (covers.loading) {
    return (
      <div className="art-year-tracks">
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
      </div>
    );
  }
  if (covers.tracks.length === 0) {
    return <Empty icon={<MusicNoteIcon size={22} />} title={t('artNoCovers')} />;
  }
  return (
    <CollectionTrackList
      title={t('artCovers')}
      countLabel={formatCount(covers.tracks.length)}
      tracks={covers.tracks}
      selectionKey={covers.selection_key}
      showAddToPlaylist
      onPlay={onPlay}
      onHover={onHover}
    />
  );
});

export const ArtistTabsPanel = memo(function ArtistTabsPanel() {
  const active = useSlice('ui.artist_tabs', (v) => v?.active ?? 'tracks');
  return (
    <div className="art-panel">
      {(active === 'tracks' || active === 'appears') && <ArtistTracksPanel />}
      {active === 'snippets' && <ArtistSnippetsPanel />}
      {active === 'covers' && <ArtistCoversPanel />}
      {active === 'albums' && <ArtistAlbumsPanel />}
      {active === 'related' && <ArtistRelatedPanel />}
      {active === 'about' && <ArtistAboutTab />}
    </div>
  );
});
