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
import { DiscIcon, Empty, Skeleton, UserIcon, VirtualGrid } from '../ui';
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

const albumRowHeight = (width: number) => width + ALBUM_CARD_TEXT;
const albumKey = (a: DiscoverAlbumCard) => a.id;
const artistKey = (a: DiscoverArtistCard) => a.id;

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

  const albumSortOptions = useMemo<ReadonlyArray<ChipOption<AlbumSort>>>(
    () => [
      { id: 'recent', label: t('discSortRecent') },
      { id: 'popular', label: t('discSortPopular') },
      { id: 'tracks', label: t('discSortTracks') },
      { id: 'az', label: t('discSortAz') },
    ],
    [t],
  );

  const artistSortOptions = useMemo<ReadonlyArray<ChipOption<ArtistSort>>>(
    () => [
      { id: 'popular', label: t('discSortPopular') },
      { id: 'trending', label: t('discSortTrending') },
      { id: 'listeners', label: t('discSortListeners') },
      { id: 'tracks', label: t('discSortTracks') },
      { id: 'star', label: t('discSortStar') },
      { id: 'az', label: t('discSortAz') },
    ],
    [t],
  );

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
  const listEmpty = isAlbums
    ? data.useYearBuckets
      ? data.yearBuckets.length === 0
      : data.albums.length === 0
    : data.artists.length === 0;

  return (
    <section data-ui="discover-catalog" className="ds-cat">
      <CatalogControls tab={data.tab} query={data.query} />

      {isAlbums ? (
        <div className="ds-cat-filters">
          <FilterRow
            options={kindOptions}
            active={data.albumKind}
            onChange={(kind) => void rpc('ui.discover_set_album_kind', { kind }).catch(() => {})}
          />
          <FilterRow
            options={albumSortOptions}
            active={data.albumSort}
            onChange={(sort) => void rpc('ui.discover_set_album_sort', { sort }).catch(() => {})}
          />
        </div>
      ) : (
        <div className="ds-cat-filters is-stack">
          <FilterRow
            options={artistSortOptions}
            active={data.artistSort}
            onChange={(sort) => void rpc('ui.discover_set_artist_sort', { sort }).catch(() => {})}
          />
          {tagOptions.length > 1 && (
            <FilterRow
              options={tagOptions}
              active={data.artistTag}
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
      ) : isAlbums && data.useYearBuckets ? (
        <div className="ds-cat-years">
          {data.yearBuckets.map((bucket) => (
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
          onNearEnd={data.hasMore ? onNearEnd : undefined}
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
          onNearEnd={data.hasMore ? onNearEnd : undefined}
        />
      )}

      {data.fetchingMore && (
        <div className="ds-cat-more">
          <Skeleton width={96} height={10} radius={999} />
        </div>
      )}

      {data.capped && !data.fetchingMore && (
        <p className="ds-cat-cap">{isAlbums ? t('discCapAlbums') : t('discCapArtists')}</p>
      )}
    </section>
  );
});
