import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryPlaylistItem, LibraryUserItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { BookmarkIcon, Empty, ListMusicIcon, Skeleton, UsersIcon, VirtualGrid } from '../ui';
import { LibraryArtistCard, LibraryPlaylistCard } from './LibraryCards';
import { SyncNoticeCard, WaitStripCard } from './LibraryNotices';
import './PlaylistsTab.css';

const EMPTY_PLAYLISTS: LibraryPlaylistItem[] = [];
const EMPTY_USERS: LibraryUserItem[] = [];

const PlaylistGroup = memo(function PlaylistGroup({
  title,
  items,
}: {
  title: string;
  items: ReadonlyArray<LibraryPlaylistItem>;
}) {
  if (items.length === 0) return null;
  return (
    <section className="lib-pl-group">
      <h3 className="lib-pl-group__title">{title}</h3>
      <div className="lib-pl-grid">
        {items.map((pl) => (
          <LibraryPlaylistCard key={pl.urn} item={pl} />
        ))}
      </div>
    </section>
  );
});

export const PlaylistsTab = memo(function PlaylistsTab() {
  const t = useT();
  const created = useSlice('ui.library_collection', (c) => c?.created_playlists ?? EMPTY_PLAYLISTS);
  const liked = useSlice('ui.library_collection', (c) => c?.liked_playlists ?? EMPTY_PLAYLISTS);
  const albums = useSlice('ui.library_collection', (c) => c?.liked_albums ?? EMPTY_PLAYLISTS);
  const loading = useSlice('ui.library_collection', (c) => c?.loading ?? false);
  const fetchingMore = useSlice('ui.library_collection', (c) => c?.fetching_more ?? false);
  const more = useSlice('ui.library_collection', (c) => c?.more ?? false);
  const filter = useSlice('ui.library_collection', (c) => c?.filter ?? '');
  const notice = useSlice('ui.library_collection', (c) => c?.notice ?? null);
  const mineWait = useSlice('ui.library_collection', (c) => c?.mine_wait ?? null);
  const likedWait = useSlice('ui.library_collection', (c) => c?.liked_wait ?? null);
  const moreRef = useRef<HTMLDivElement | null>(null);

  const loadMore = useCallback(() => {
    if (!more || loading || fetchingMore) return;
    void rpc('ui.library_more', { section: 'playlists' }).catch(() => {});
  }, [more, loading, fetchingMore]);

  useEffect(() => {
    if (!more || loading || fetchingMore) return;
    const node = moreRef.current;
    if (!node || typeof IntersectionObserver === 'undefined') {
      loadMore();
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) loadMore();
      },
      { rootMargin: '420px 0px' },
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, [more, loading, fetchingMore, loadMore]);

  const onRetry = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'collection' }).catch(() => {});
  }, []);

  if (loading && created.length === 0 && liked.length === 0 && albums.length === 0) {
    return (
      <div className="lib-pl-grid">
        {Array.from({ length: 8 }, (_, i) => (
          <Skeleton key={i} height={210} radius={16} />
        ))}
      </div>
    );
  }

  const totalEmpty = created.length === 0 && liked.length === 0 && albums.length === 0;
  if (totalEmpty) {
    if (filter.trim()) return <Empty compact title={t('libNoMatches')} />;
    if (notice) return <SyncNoticeCard notice={notice} onRetry={onRetry} scope="playlists" />;
    return <Empty compact icon={<ListMusicIcon size={22} />} title={t('libNoPlaylists')} />;
  }

  return (
    <div className="lib-pl-sections">
      {mineWait ? (
        <WaitStripCard
          icon={<ListMusicIcon size={16} />}
          title={t('libYourPlaylists')}
          notice={mineWait}
          scope="playlists"
        />
      ) : (
        <PlaylistGroup title={t('libYourPlaylists')} items={created} />
      )}
      {likedWait ? (
        <WaitStripCard
          icon={<BookmarkIcon size={16} />}
          title={t('libLikedPlaylists')}
          notice={likedWait}
          scope="playlists"
        />
      ) : (
        <>
          <PlaylistGroup title={t('libLikedPlaylists')} items={liked} />
          <PlaylistGroup title={t('libLikedAlbums')} items={albums} />
        </>
      )}
      {more && <div ref={moreRef} className="lib-pl-more" aria-hidden="true" />}
    </div>
  );
});

export const FollowingTab = memo(function FollowingTab() {
  const t = useT();
  const users = useSlice('ui.library_collection', (c) => c?.users ?? EMPTY_USERS);
  const loading = useSlice('ui.library_collection', (c) => c?.loading ?? false);
  const more = useSlice('ui.library_collection', (c) => c?.more ?? false);
  const filter = useSlice('ui.library_collection', (c) => c?.filter ?? '');
  const notice = useSlice('ui.library_collection', (c) => c?.notice ?? null);

  const onNearEnd = useCallback(() => {
    if (!more) return;
    void rpc('ui.library_more', { section: 'following' }).catch(() => {});
  }, [more]);

  const onRetry = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'collection' }).catch(() => {});
  }, []);

  const getKey = useCallback((u: LibraryUserItem) => u.urn, []);
  const renderItem = useCallback((u: LibraryUserItem) => <LibraryArtistCard item={u} />, []);

  if (loading && users.length === 0) {
    return (
      <div className="lib-pl-grid">
        {Array.from({ length: 8 }, (_, i) => (
          <Skeleton key={i} height={210} radius={18} />
        ))}
      </div>
    );
  }

  if (users.length === 0) {
    if (filter.trim()) return <Empty compact title={t('libNoMatches')} />;
    if (notice) return <SyncNoticeCard notice={notice} onRetry={onRetry} scope="followings" />;
    return <Empty compact icon={<UsersIcon size={22} />} title={t('libNotFollowing')} />;
  }

  return (
    <div className="lib-list-wrap">
      <VirtualGrid
        items={users}
        minColumnWidth={160}
        rowHeight={220}
        gap={16}
        overscan={3}
        useMainScroll
        getKey={getKey}
        renderItem={renderItem}
        onNearEnd={more ? onNearEnd : undefined}
        className="lib-vlist"
      />
    </div>
  );
});
