import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryPlaylistItem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { SyncNoticeCard } from '../library/LibraryNotices';
import { openPlaylistMenu } from '../menu';
import { navigate } from '../router';
import {
  Button,
  CloudOffIcon,
  CollectionTrackList,
  DiscIcon,
  Empty,
  formatCount,
  imageProxyUrl,
  LockIcon,
  MusicNoteIcon,
  PlayIcon,
  RefreshIcon,
  SafeImg,
  Skeleton,
  VirtualGrid,
} from '../ui';
import { UserConnectionsPanel } from './UserConnectionsTab';
import './UserTabsSection.css';

const UserTracksPanel = memo(function UserTracksPanel() {
  const t = useT();
  const data = useSlice('ui.user_tracks', (v) => v);
  const isOwnProfile = useSlice('ui.user_hero', (h) => h?.is_own_profile ?? false);

  const onPlay = useCallback((index: number) => {
    void rpc('ui.user_play_track', { index }).catch(() => {});
  }, []);

  const onHover = useCallback((urn: string | null) => {
    void rpc('ui.user_hover', { urn }).catch(() => {});
  }, []);

  const onMore = useCallback(() => {
    void rpc('ui.user_more').catch(() => {});
  }, []);

  const onRetry = useCallback(() => {
    void rpc('ui.user_retry', { scope: 'tab' }).catch(() => {});
  }, []);

  if (!data) return null;

  if (data.loading) {
    return (
      <div className="usr-skel-list">
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
        <Skeleton height={56} radius={14} />
      </div>
    );
  }

  if (data.private_blocked) {
    return <Empty icon={<LockIcon size={22} />} title={t('usrPrivateTab')} />;
  }

  if (data.tracks.length === 0 && data.notice) {
    return (
      <SyncNoticeCard
        notice={data.notice}
        onRetry={onRetry}
        ownedByMe={isOwnProfile}
        scope={data.tab === 'likes' ? 'likes' : 'tracks'}
      />
    );
  }

  if (data.tracks.length === 0 && data.error) {
    return (
      <Empty
        icon={<CloudOffIcon size={22} />}
        title={data.searching ? t('usrSearchError') : t('libSyncFailed')}
        hint={data.error}
        actionLabel={t('retry')}
        actionIcon={<RefreshIcon size={14} />}
        onAction={onRetry}
      />
    );
  }

  if (data.tracks.length === 0) {
    const emptyTitle = data.searching
      ? t('usrSearchEmpty')
      : data.tab === 'likes'
        ? t('usrNoLikes')
        : t('usrNoTracks');
    return <Empty icon={<MusicNoteIcon size={22} />} title={emptyTitle} />;
  }

  const listTitle =
    data.tab === 'popular'
      ? t('usrPopular')
      : data.tab === 'likes'
        ? t('usrLikes')
        : t('usrTracks');

  return (
    <CollectionTrackList
      title={listTitle}
      countLabel={formatCount(data.tracks.length)}
      tracks={data.tracks}
      selectionKey={data.selection_key}
      showAddToPlaylist
      onPlay={onPlay}
      onHover={onHover}
      onNearEnd={data.more && !data.loading_more ? onMore : undefined}
      fetchingMore={data.loading_more}
    />
  );
});

const UserPlaylistCard = memo(function UserPlaylistCard({ item }: { item: LibraryPlaylistItem }) {
  const t = useT();
  const cover = imageProxyUrl(item.cover_raw, 't500x500');

  return (
    <div
      data-ui="playlist-card"
      role="button"
      tabIndex={0}
      onClick={() => navigate(`/playlist/${encodeURIComponent(item.urn)}`)}
      onContextMenu={(e) => openPlaylistMenu(e, item.urn)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          navigate(`/playlist/${encodeURIComponent(item.urn)}`);
        }
      }}
      className="usr-pl-card"
    >
      <div className="usr-pl-card__art">
        <SafeImg
          src={cover}
          alt={item.title}
          loading="lazy"
          decoding="async"
          draggable={false}
          fallback={<DiscIcon size={34} />}
        />
        <button
          type="button"
          aria-label={t('play')}
          onClick={(e) => {
            e.stopPropagation();
            void rpc('ui.user_play_playlist', { urn: item.urn }).catch(() => {});
          }}
          className="usr-pl-card__play"
        >
          <PlayIcon size={14} />
        </button>
      </div>
      <div>
        <p className="usr-pl-card__title">{item.title}</p>
        {item.track_count != null && (
          <p className="usr-pl-card__sub">{t('plTracksCount', { count: item.track_count })}</p>
        )}
      </div>
    </div>
  );
});

const UserPlaylistsPanel = memo(function UserPlaylistsPanel() {
  const t = useT();
  const data = useSlice('ui.user_playlists', (v) => v);
  const isOwnProfile = useSlice('ui.user_hero', (h) => h?.is_own_profile ?? false);

  const onMore = useCallback(() => {
    void rpc('ui.user_more').catch(() => {});
  }, []);

  const onRetry = useCallback(() => {
    void rpc('ui.user_retry', { scope: 'tab' }).catch(() => {});
  }, []);

  const getKey = useCallback((p: LibraryPlaylistItem, i: number) => `${p.urn}-${i}`, []);
  const renderItem = useCallback((p: LibraryPlaylistItem) => <UserPlaylistCard item={p} />, []);

  if (!data) return null;

  if (data.loading) {
    return (
      <div className="usr-skel-grid">
        <Skeleton height={248} radius={20} />
        <Skeleton height={248} radius={20} />
        <Skeleton height={248} radius={20} />
        <Skeleton height={248} radius={20} />
      </div>
    );
  }

  if (data.private_blocked) {
    return <Empty icon={<LockIcon size={22} />} title={t('usrPrivateTab')} />;
  }

  if (data.items.length === 0 && data.notice) {
    return (
      <SyncNoticeCard
        notice={data.notice}
        onRetry={onRetry}
        ownedByMe={isOwnProfile}
        scope="playlists"
      />
    );
  }

  if (data.items.length === 0 && data.error) {
    return (
      <Empty
        icon={<CloudOffIcon size={22} />}
        title={data.searching ? t('usrSearchError') : t('libSyncFailed')}
        hint={data.error}
        actionLabel={t('retry')}
        actionIcon={<RefreshIcon size={14} />}
        onAction={onRetry}
      />
    );
  }

  if (data.items.length === 0) {
    return (
      <Empty
        icon={<DiscIcon size={22} />}
        title={data.searching ? t('usrSearchEmpty') : t('usrNoPlaylists')}
      />
    );
  }

  return (
    <>
      <VirtualGrid
        items={data.items}
        minColumnWidth={196}
        rowHeight={268}
        gap={20}
        overscan={3}
        useMainScroll
        getKey={getKey}
        renderItem={renderItem}
        onNearEnd={data.more && !data.loading_more ? onMore : undefined}
      />
      {data.more && (
        <div className="usr-more-bar">
          <Button variant="ghost" size="sm" disabled={data.loading_more} onClick={onMore}>
            {t('usrLoadMore')}
          </Button>
        </div>
      )}
    </>
  );
});

export const UserTabsPanel = memo(function UserTabsPanel() {
  const active = useSlice('ui.user_tabs', (v) => v?.active ?? 'popular');
  return (
    <div className="usr-panel">
      {(active === 'popular' || active === 'tracks' || active === 'likes') && (
        <ProfileScope id="user-tab-panel">
          <UserTracksPanel />
        </ProfileScope>
      )}
      {active === 'playlists' && (
        <ProfileScope id="user-tab-panel">
          <UserPlaylistsPanel />
        </ProfileScope>
      )}
      {(active === 'followers' || active === 'following') && <UserConnectionsPanel />}
    </div>
  );
});
