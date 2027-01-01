import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { UserTabId } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { goBack, navigate, useCanGoBack } from '../router';
import { StudioCard, useArtistStudio } from '../studio';
import {
  ArrowLeftIcon,
  Button,
  CloseIcon,
  DatabaseIcon,
  Empty,
  formatCount,
  LockIcon,
  RefreshIcon,
  SearchIcon,
  Skeleton,
  UserIcon,
} from '../ui';
import { type TabDescriptor, TabDock } from './TabDock';
import { UserHeroSection } from './UserHeroSection';
import { UserMyMusic } from './UserMyMusic';
import { UserTabsPanel } from './UserTabsSection';
import './UserPage.css';

function tabLabelKey(id: UserTabId): MessageKey {
  switch (id) {
    case 'popular':
      return 'usrPopular';
    case 'tracks':
      return 'usrTracks';
    case 'playlists':
      return 'usrPlaylists';
    case 'likes':
      return 'usrLikes';
    case 'followers':
      return 'usrFollowers';
    case 'following':
      return 'usrFollowing';
  }
}

const FollowersTabCountLeaf = memo(function FollowersTabCountLeaf() {
  const count = useSlice('ui.user_follow', (f) => f?.followers_count);
  if (count == null) return null;
  return <span className="pp-dock__count">{formatCount(count)}</span>;
});

const UserTabControls = memo(function UserTabControls() {
  const t = useT();
  const active = useSlice('ui.user_tabs', (v) => v?.active ?? 'popular');
  const rawTabs = useSlice('ui.user_tabs', (v) => v?.tabs);
  const searchable = useSlice('ui.user_tabs', (v) => v?.searchable ?? false);
  const serverQuery = useSlice('ui.user_tabs', (v) => v?.query ?? '');
  const [input, setInput] = useState(serverQuery);
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    setInput(serverQuery);
  }, [serverQuery]);

  useEffect(
    () => () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    },
    [],
  );

  const onInput = useCallback((next: string) => {
    setInput(next);
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => {
      void rpc('ui.user_set_query', { query: next }).catch(() => {});
    }, 280);
  }, []);

  const onClear = useCallback(() => {
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    setInput('');
    void rpc('ui.user_set_query', { query: '' }).catch(() => {});
  }, []);

  const tabs = useMemo<ReadonlyArray<TabDescriptor<UserTabId>>>(
    () =>
      (rawTabs ?? []).map((item) => ({
        id: item.id,
        label: t(tabLabelKey(item.id)),
        count: item.id === 'followers' ? undefined : item.count,
        countNode: item.id === 'followers' ? <FollowersTabCountLeaf /> : undefined,
      })),
    [rawTabs, t],
  );

  const onTabChange = useCallback((tab: UserTabId) => {
    void rpc('ui.user_set_tab', { tab }).catch(() => {});
  }, []);

  const scopeLabel = active === 'playlists' ? t('usrPlaylists') : t('usrTracks');

  return (
    <div className="usr-controls">
      <TabDock tabs={tabs} active={active} onChange={onTabChange} />
      <div className="usr-search">
        <span className="usr-search__icon" aria-hidden="true">
          <SearchIcon size={15} />
        </span>
        <input
          type="text"
          value={input}
          disabled={!searchable}
          onChange={(e) => onInput(e.target.value)}
          placeholder={
            searchable
              ? t('usrSearchPlaceholder', { scope: scopeLabel })
              : t('usrSearchUnavailable')
          }
          className="usr-search__input"
        />
        <div className="usr-search__tail">
          {input && searchable && (
            <button
              type="button"
              onClick={onClear}
              aria-label={t('usrSearchClear')}
              title={t('usrSearchClear')}
              className="usr-search__clear"
            >
              <CloseIcon size={12} />
            </button>
          )}
          <span className="usr-search__db">
            <DatabaseIcon size={9} />
            <span>DB</span>
          </span>
        </div>
      </div>
    </div>
  );
});

const UserSkeleton = memo(function UserSkeleton() {
  return (
    <div className="art-skel">
      <div className="art-skel__hero">
        <Skeleton width={164} height={164} radius={30} />
        <div className="art-skel__col">
          <Skeleton width={170} height={22} radius={999} />
          <Skeleton width="52%" height={56} radius={16} />
          <Skeleton width="72%" height={20} radius={10} />
          <Skeleton width={320} height={42} radius={999} />
        </div>
      </div>
      <Skeleton height={48} radius={16} />
      <Skeleton height={280} radius={22} />
    </div>
  );
});

const ProfileStudioBanner = memo(function ProfileStudioBanner() {
  const t = useT();
  const isOwn = useSlice('ui.user_hero', (h) => Boolean(h?.loaded && h.is_own_profile));
  const { isArtist, profileDismissed, dismissProfile, openStudio } = useArtistStudio();
  if (!isOwn || !isArtist || profileDismissed) return null;
  return (
    <StudioCard
      variant="profile"
      onOpen={openStudio}
      onDismiss={dismissProfile}
      labels={{
        badge: t('studioBadge'),
        title: t('studioCardTitle'),
        subtitle: t('studioCardSubProfile'),
        chips: [
          t('studioChipXray'),
          t('studioChipSoundMap'),
          t('studioChipGeo'),
          t('studioChipPromo'),
        ],
        cta: t('studioOpenCta'),
        dismissAria: t('studioDismiss'),
      }}
    />
  );
});

const UserGate = memo(function UserGate({ urn }: { urn: string }) {
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    if (failed) return;
    let active = true;
    void queueUserMount(urn).catch(() => {
      if (active) setFailed(true);
    });
    return () => {
      active = false;
    };
  }, [urn, failed]);
  const t = useT();
  const gate = useSlice('ui.user_hero', (h) => {
    if (h?.urn !== urn) return 'loading';
    if (h.loaded) return 'ok';
    if (h?.error_kind) return `kind:${h.error_kind}:${h.error ?? ''}`;
    if (h?.error) return `kind:failed:${h.error}`;
    return 'loading';
  });

  if (failed) {
    return (
      <div data-ui="error-state" className="usr-page__error">
        <Empty
          icon={<UserIcon size={24} />}
          title={t('libSyncFailed')}
          actionLabel={t('retry')}
          actionIcon={<RefreshIcon size={14} />}
          onAction={() => setFailed(false)}
        />
      </div>
    );
  }
  if (gate === 'loading') return <UserSkeleton />;

  if (gate.startsWith('kind:')) {
    const rest = gate.slice(5);
    const sep = rest.indexOf(':');
    const kind = sep >= 0 ? rest.slice(0, sep) : rest;
    const detail = sep >= 0 ? rest.slice(sep + 1) : '';
    if (kind === 'not_found') {
      return (
        <div data-ui="error-state" className="usr-page__error">
          <Empty
            icon={<UserIcon size={24} />}
            title={t('usrNotFound')}
            hint={t('usrNotFoundHint')}
            actionLabel={t('navHome')}
            onAction={() => navigate('/home')}
          />
        </div>
      );
    }
    if (kind === 'private') {
      return (
        <div data-ui="error-state" className="usr-page__error">
          <Empty
            icon={<LockIcon size={24} />}
            title={t('usrPrivate')}
            hint={t('usrPrivateHint')}
            actionLabel={t('navHome')}
            onAction={() => navigate('/home')}
          />
        </div>
      );
    }
    if (kind === 'signed_out') {
      return (
        <div data-ui="error-state" className="usr-page__error">
          <Empty
            icon={<UserIcon size={24} />}
            title={t('usrSignedOut')}
            hint={t('usrSignedOutHint')}
            actionLabel={t('signIn')}
            onAction={() =>
              void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {})
            }
          />
        </div>
      );
    }
    return (
      <div data-ui="error-state" className="usr-page__error">
        <Empty
          icon={<UserIcon size={24} />}
          title={t('libSyncFailed')}
          hint={detail}
          actionLabel={t('retry')}
          actionIcon={<RefreshIcon size={14} />}
          onAction={() => void rpc('ui.user_retry', { scope: 'profile' }).catch(() => {})}
        />
      </div>
    );
  }

  return (
    <>
      <ProfileScope id="user-hero">
        <UserHeroSection />
      </ProfileScope>
      <ProfileScope id="user-my-music">
        <UserMyMusic />
      </ProfileScope>
      <ProfileScope id="user-studio-banner">
        <ProfileStudioBanner />
      </ProfileScope>
      <ProfileScope id="user-tabs-dock">
        <UserTabControls />
      </ProfileScope>
      <UserTabsPanel />
    </>
  );
});

let userMountChain: Promise<unknown> = Promise.resolve();

function queueUserMount(urn: string | null) {
  const pending = userMountChain.then(() => rpc('ui.user_mount', { urn }));
  userMountChain = pending.catch(() => {});
  return pending;
}

export const UserPage = memo(function UserPage({ urn }: { urn: string }) {
  const t = useT();
  const canBack = useCanGoBack();

  useEffect(
    () => () => {
      void queueUserMount(null);
    },
    [],
  );

  return (
    <section data-ui="page" data-page="user" className="usr-page">
      {canBack && (
        <div className="usr-page__top">
          <Button variant="ghost" size="sm" icon={<ArrowLeftIcon size={14} />} onClick={goBack}>
            {t('back')}
          </Button>
        </div>
      )}
      <UserGate key={urn} urn={urn} />
    </section>
  );
});
