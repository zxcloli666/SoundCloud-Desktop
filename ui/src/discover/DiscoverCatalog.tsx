import { memo, useCallback, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type {
  AlbumSort,
  ArtistSort,
  DiscoverAlbumCard,
  DiscoverAlbumKindFilter,
  DiscoverArtistCard,
} from '../core/gen/rpc';
import { useT } from '../i18n';
import { DiscIcon, Empty, Shelf, Skeleton, UserIcon, VirtualGrid } from '../ui';
import {
  ALBUM_CARD_TEXT,
  AlbumGridCard,
  ARTIST_CARD_HEIGHT,
  ArtistGridCard,
} from './DiscoverCards';
import {
  AlbumSkeleton,
  ArtistSkeleton,
  CatalogControls,
  type ChipOption,
  FilterRow,
} from './DiscoverCatalogControls';
import './DiscoverCatalog.css';

type AlbumViewOption = 'feed' | AlbumSort;

const albumRowHeight = (width: number) => width + ALBUM_CARD_TEXT;
const albumKey = (a: DiscoverAlbumCard) => a.id;
const artistKey = (a: DiscoverArtistCard) => a.id;

const AlbumFeedShelfRow = memo(function AlbumFeedShelfRow({
  title,
  subtitle,
  items,
}: {
  title: string;
  subtitle: string;
  items: ReadonlyArray<DiscoverAlbumCard>;
}) {
  const t = useT();
  if (items.length === 0) return null;

  return (
    <section className="ds-feed-shelf">
      <div className="ds-feed-shelf__head">
        <div className="ds-feed-shelf__titles">
          <h3 className="ds-feed-shelf__title">{title}</h3>
          <span className="ds-feed-shelf__sub">{subtitle}</span>
        </div>
        <span className="ds-feed-shelf__cnt">{items.length}</span>
      </div>
      <Shelf itemWidth={180} gap={18} prevLabel={t('back')} nextLabel={t('open')}>
        {items.map((album) => (
          <div key={album.id} className="ds-feed-item">
            <AlbumGridCard album={album} />
          </div>
        ))}
      </Shelf>
    </section>
  );
});

export const DiscoverCatalog = memo(function DiscoverCatalog() {
  const t = useT();
  const data = useSlice('ui.discover_catalog', (v) => v);
  const renderAlbum = useCallback((a: DiscoverAlbumCard) => <AlbumGridCard album={a} />, []);
  const renderArtist = useCallback((a: DiscoverArtistCard) => <ArtistGridCard artist={a} />, []);
  const onNearEnd = useCallback(() => {
    void rpc('ui.discover_more').catch(() => {});
  }, []);

  const kindOptions = useMemo<ReadonlyArray<ChipOption<DiscoverAlbumKindFilter>>>(
    () => [
      { id: 'all', label: t('discAllKinds') },
      { id: 'album', label: t('discAlbumKindAlbum') },
      { id: 'ep', label: t('discAlbumKindEp') },
      { id: 'single', label: t('discAlbumKindSingle') },
      { id: 'compilation', label: t('discAlbumKindCompilation') },
    ],
    [t],
  );

  const albumViewOptions = useMemo<ReadonlyArray<ChipOption<AlbumViewOption>>>(
    () => [
      { id: 'feed', label: t('discSortTaste') },
      { id: 'recent', label: t('discSortRecent') },
      { id: 'popular', label: t('discSortPopular') },
      { id: 'tracks', label: t('discSortTracks') },
      { id: 'az', label: t('discSortAz') },
    ],
    [t],
  );

  const artistSortOptions = useMemo<ReadonlyArray<ChipOption<ArtistSort>>>(
    () => [
      { id: 'taste', label: t('discSortTaste') },
      { id: 'popular', label: t('discSortPopular') },
      { id: 'trending', label: t('discSortTrending') },
      { id: 'listeners', label: t('discSortListeners') },
      { id: 'tracks', label: t('discSortTracks') },
      { id: 'star', label: t('discSortStar') },
      { id: 'az', label: t('discSortAz') },
    ],
    [t],
  );

  const onAlbumViewChange = useCallback((next: AlbumViewOption) => {
    if (next === 'feed') {
      void rpc('ui.discover_set_album_mode', { mode: 'feed' }).catch(() => {});
      return;
    }
    void rpc('ui.discover_set_album_sort', { sort: next }).catch(() => {});
  }, []);

  const onBrowseCatalog = useCallback(() => {
    void rpc('ui.discover_set_album_mode', { mode: 'catalog' }).catch(() => {});
  }, []);

  const tags = data?.tags;
  const tagOptions = useMemo<ReadonlyArray<ChipOption<string>>>(
    () => [
      { id: 'all', label: t('discAllTags') },
      ...(tags ?? []).map((tg) => ({ id: tg.id, label: tg.label, count: tg.count })),
    ],
    [t, tags],
  );

  if (!data) return null;

  const isAlbums = data.tab === 'albums';
  const hasQuery = data.query.trim().length > 0;
  const feed = data.feed;
  const useFeed = isAlbums && data.album_mode === 'feed' && !hasQuery && Boolean(feed);
  const feedEmpty =
    !feed ||
    (feed.today.items.length === 0 &&
      feed.week.items.length === 0 &&
      feed.for_you.items.length === 0);
  const listEmpty = isAlbums
    ? useFeed
      ? feedEmpty
      : data.use_year_buckets
        ? data.year_buckets.length === 0
        : data.albums.length === 0
    : data.artists.length === 0;

  const activeAlbumView: AlbumViewOption = useFeed ? 'feed' : data.album_sort;
  const todayDays = feed?.today.window_days ?? 1;
  const todaySub =
    todayDays <= 1 ? t('discFeedTodayDay') : t('discFeedWindowDays', { count: todayDays });
  const weekDays = feed?.week.window_days ?? 7;
  const weekSub = t('discFeedWindowDays', { count: weekDays });
  const forYouSub = feed?.personalized ? t('discFeedForYouSub') : t('discFeedCatalogSub');

  return (
    <section data-ui="discover-catalog" className="ds-cat">
      <CatalogControls tab={data.tab} query={data.query} />

      {isAlbums ? (
        <div className="ds-cat-filters">
          <FilterRow
            options={kindOptions}
            active={data.album_kind}
            onChange={(kind) => void rpc('ui.discover_set_album_kind', { kind }).catch(() => {})}
          />
          <FilterRow
            options={albumViewOptions}
            active={activeAlbumView}
            onChange={onAlbumViewChange}
          />
        </div>
      ) : (
        <div className="ds-cat-filters is-stack">
          <FilterRow
            options={artistSortOptions}
            active={data.artist_sort}
            onChange={(sort) => void rpc('ui.discover_set_artist_sort', { sort }).catch(() => {})}
          />
          {tagOptions.length > 1 && (
            <FilterRow
              options={tagOptions}
              active={data.artist_tag}
              onChange={(tag) => void rpc('ui.discover_set_artist_tag', { tag }).catch(() => {})}
              wrap
            />
          )}
        </div>
      )}

      {data.loading ? (
        isAlbums ? (
          <AlbumSkeleton count={10} />
        ) : (
          <ArtistSkeleton count={10} />
        )
      ) : data.error && listEmpty ? (
        <Empty
          icon={isAlbums ? <DiscIcon size={22} /> : <UserIcon size={22} />}
          title={t('homeLoadFailed')}
          actionLabel={t('retry')}
          onAction={() => void rpc('ui.discover_retry', { scope: 'catalog' }).catch(() => {})}
        />
      ) : listEmpty ? (
        <Empty
          icon={isAlbums ? <DiscIcon size={22} /> : <UserIcon size={22} />}
          title={
            data.query
              ? t('discNoMatches', { query: data.query })
              : isAlbums
                ? t('discNoAlbums')
                : t('discNoArtists')
          }
        />
      ) : useFeed && feed ? (
        <div className="ds-feed-shelves">
          <AlbumFeedShelfRow
            title={t('discFeedTodayTitle')}
            subtitle={todaySub}
            items={feed.today.items}
          />
          <AlbumFeedShelfRow
            title={t('discFeedWeekTitle')}
            subtitle={weekSub}
            items={feed.week.items}
          />
          <AlbumFeedShelfRow
            title={t('discFeedForYouTitle')}
            subtitle={forYouSub}
            items={feed.for_you.items}
          />
          <div className="ds-feed-foot">
            <button type="button" onClick={onBrowseCatalog} className="ds-feed-browse">
              {t('discBrowseCatalog')}
            </button>
          </div>
        </div>
      ) : isAlbums && data.use_year_buckets ? (
        <div className="ds-cat-years">
          {data.year_buckets.map((bucket) => (
            <section key={bucket.year} className="ds-cat-year">
              <h3 className="ds-cat-year__head">
                <span className="ds-cat-year__num">{bucket.year}</span>
                <span className="ds-cat-year__cnt">{bucket.items.length}</span>
              </h3>
              <VirtualGrid
                items={bucket.items}
                minColumnWidth={180}
                rowHeight={albumRowHeight}
                gap={20}
                overscan={1}
                useMainScroll
                getKey={albumKey}
                renderItem={renderAlbum}
              />
            </section>
          ))}
        </div>
      ) : isAlbums ? (
        <VirtualGrid
          items={data.albums}
          minColumnWidth={180}
          rowHeight={albumRowHeight}
          gap={20}
          overscan={3}
          useMainScroll
          getKey={albumKey}
          renderItem={renderAlbum}
          onNearEnd={data.has_more ? onNearEnd : undefined}
        />
      ) : (
        <VirtualGrid
          items={data.artists}
          minColumnWidth={200}
          rowHeight={ARTIST_CARD_HEIGHT}
          gap={12}
          overscan={3}
          useMainScroll
          getKey={artistKey}
          renderItem={renderArtist}
          onNearEnd={data.has_more ? onNearEnd : undefined}
        />
      )}

      {data.fetching_more && (
        <div className="ds-cat-more">
          <Skeleton width={96} height={10} radius={999} />
        </div>
      )}

      {data.capped && !data.fetching_more && (
        <p className="ds-cat-cap">{isAlbums ? t('discCapAlbums') : t('discCapArtists')}</p>
      )}
    </section>
  );
});
