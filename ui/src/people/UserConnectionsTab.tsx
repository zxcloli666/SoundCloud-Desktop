import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryUserItem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { SyncNoticeCard } from '../library/LibraryNotices';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import {
  Button,
  CloudOffIcon,
  Empty,
  formatCount,
  imageProxyUrl,
  LockIcon,
  RefreshIcon,
  SafeImg,
  Skeleton,
  UsersIcon,
  VirtualGrid,
} from '../ui';

const ConnectionCard = memo(function ConnectionCard({
  user,
  followersLabel,
}: {
  user: LibraryUserItem;
  followersLabel: string;
}) {
  const src = imageProxyUrl(user.avatar_raw, 't200x200');
  return (
    <button
      type="button"
      onClick={() => navigate(`/user/${encodeURIComponent(user.urn)}`)}
      className="usr-conn-card"
    >
      <span className="usr-conn-card__av">
        <SafeImg
          src={src}
          alt=""
          width={76}
          height={76}
          loading="lazy"
          decoding="async"
          draggable={false}
          className="usr-conn-card__img"
          fallback={
            <span className="usr-conn-card__init" aria-hidden="true">
              {user.username.slice(0, 2).toUpperCase()}
            </span>
          }
        />
      </span>
      <p className="usr-conn-card__name">
        <StyledNick userId={user.urn} name={user.username} compact />
      </p>
      {user.followers != null && (
        <p className="usr-conn-card__meta">
          {formatCount(user.followers)} {followersLabel}
        </p>
      )}
    </button>
  );
});

const ConnectionsMoreBar = memo(function ConnectionsMoreBar({
  more,
  loadingMore,
  onMore,
}: {
  more: boolean;
  loadingMore: boolean;
  onMore: () => void;
}) {
  const t = useT();
  if (!more) return null;
  return (
    <div className="usr-more-bar">
      <Button variant="ghost" size="sm" disabled={loadingMore} onClick={onMore}>
        {t('usrLoadMore')}
      </Button>
    </div>
  );
});

export const UserConnectionsPanel = memo(function UserConnectionsPanel() {
  const t = useT();
  const data = useSlice('ui.user_connections', (v) => v);
  const isOwnProfile = useSlice('ui.user_hero', (h) => h?.is_own_profile ?? false);

  const onMore = useCallback(() => {
    void rpc('ui.user_more').catch(() => {});
  }, []);

  const onRetry = useCallback(() => {
    void rpc('ui.user_retry', { scope: 'tab' }).catch(() => {});
  }, []);

  const followersLabel = t('usrFollowers');
  const getKey = useCallback((u: LibraryUserItem) => u.urn, []);
  const renderItem = useCallback(
    (u: LibraryUserItem) => <ConnectionCard user={u} followersLabel={followersLabel} />,
    [followersLabel],
  );

  if (!data) return null;

  if (data.loading) {
    return (
      <ProfileScope id="user-tab-panel">
        <div className="usr-skel-grid">
          <Skeleton height={204} radius={22} />
          <Skeleton height={204} radius={22} />
          <Skeleton height={204} radius={22} />
          <Skeleton height={204} radius={22} />
        </div>
      </ProfileScope>
    );
  }

  if (data.private_blocked) {
    return (
      <ProfileScope id="user-tab-panel">
        <Empty icon={<LockIcon size={22} />} title={t('usrPrivateTab')} />
      </ProfileScope>
    );
  }

  if (data.users.length === 0 && data.notice) {
    return (
      <ProfileScope id="user-tab-panel">
        <SyncNoticeCard
          notice={data.notice}
          onRetry={onRetry}
          ownedByMe={isOwnProfile}
          scope="followings"
        />
      </ProfileScope>
    );
  }

  if (data.users.length === 0 && data.error) {
    return (
      <ProfileScope id="user-tab-panel">
        <Empty
          icon={<CloudOffIcon size={22} />}
          title={t('libSyncFailed')}
          hint={data.error}
          actionLabel={t('retry')}
          actionIcon={<RefreshIcon size={14} />}
          onAction={onRetry}
        />
      </ProfileScope>
    );
  }

  if (data.users.length === 0) {
    return (
      <ProfileScope id="user-tab-panel">
        <Empty
          icon={<UsersIcon size={22} />}
          title={data.mode === 'followers' ? t('usrNoFollowers') : t('usrNoFollowings')}
        />
      </ProfileScope>
    );
  }

  return (
    <>
      <ProfileScope id="user-virtual-window">
        <VirtualGrid
          items={data.users}
          minColumnWidth={188}
          rowHeight={208}
          gap={18}
          overscan={1}
          useMainScroll
          getKey={getKey}
          renderItem={renderItem}
          onNearEnd={data.more && !data.loading_more ? onMore : undefined}
        />
      </ProfileScope>
      <ProfileScope id="user-tab-panel">
        <ConnectionsMoreBar more={data.more} loadingMore={data.loading_more} onMore={onMore} />
      </ProfileScope>
    </>
  );
});
