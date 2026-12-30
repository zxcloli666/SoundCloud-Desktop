import { memo, useCallback, useEffect, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type { ArtistTabId } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { goBack, navigate, useCanGoBack } from '../router';
import { ArrowLeftIcon, Button, Empty, MicVocalIcon, RefreshIcon, Skeleton } from '../ui';
import { ArtistHeroSection } from './ArtistHeroSection';
import { ArtistTabsPanel } from './ArtistTabsSection';
import { ArtistWaveSection } from './ArtistWaveSection';
import { type TabDescriptor, TabDock } from './TabDock';
import './ArtistPage.css';

function tabLabelKey(id: ArtistTabId): MessageKey {
  switch (id) {
    case 'tracks':
      return 'artTracks';
    case 'appears':
      return 'artAppearsOn';
    case 'snippets':
      return 'artSnippets';
    case 'covers':
      return 'artCovers';
    case 'albums':
      return 'artAlbums';
    case 'related':
      return 'artRelated';
    case 'about':
      return 'artAbout';
  }
}

const ArtistTabBar = memo(function ArtistTabBar() {
  const t = useT();
  const active = useSlice('ui.artist_tabs', (v) => v?.active ?? 'tracks');
  const rawTabs = useSlice('ui.artist_tabs', (v) => v?.tabs);

  const tabs = useMemo<ReadonlyArray<TabDescriptor<ArtistTabId>>>(
    () =>
      (rawTabs ?? []).map((item) => ({
        id: item.id,
        label: t(tabLabelKey(item.id)),
        count: item.count,
      })),
    [rawTabs, t],
  );

  const onChange = useCallback((tab: ArtistTabId) => {
    void rpc('ui.artist_set_tab', { tab }).catch(() => {});
  }, []);

  return <TabDock tabs={tabs} active={active} onChange={onChange} />;
});

const ArtistSkeleton = memo(function ArtistSkeleton() {
  return (
    <div className="art-skel">
      <div className="art-skel__hero">
        <Skeleton width={164} height={164} radius={30} />
        <div className="art-skel__col">
          <Skeleton width={150} height={22} radius={999} />
          <Skeleton width="58%" height={56} radius={16} />
          <Skeleton width="76%" height={20} radius={10} />
          <Skeleton width={280} height={42} radius={999} />
        </div>
      </div>
      <Skeleton height={80} radius={22} />
      <Skeleton height={240} radius={22} />
    </div>
  );
});

const ArtistGate = memo(function ArtistGate() {
  const t = useT();
  const gate = useSlice('ui.artist_hero', (h) => {
    if (h?.loaded) return 'ok';
    if (h?.not_found) return '404';
    if (h?.error) return `err:${h.error}`;
    return 'loading';
  });

  if (gate === 'loading') return <ArtistSkeleton />;

  if (gate === '404') {
    return (
      <div data-ui="error-state" className="art-page__error">
        <Empty
          icon={<MicVocalIcon size={24} />}
          title={t('artNotFound')}
          hint={t('artNotFoundHint')}
          actionLabel={t('navHome')}
          onAction={() => navigate('/home')}
        />
      </div>
    );
  }

  if (gate.startsWith('err:')) {
    return (
      <div data-ui="error-state" className="art-page__error">
        <Empty
          icon={<MicVocalIcon size={24} />}
          title={t('libSyncFailed')}
          hint={gate.slice(4)}
          actionLabel={t('retry')}
          actionIcon={<RefreshIcon size={14} />}
          onAction={() => void rpc('ui.artist_retry', { scope: 'artist' }).catch(() => {})}
        />
      </div>
    );
  }

  return (
    <>
      <ProfileScope id="artist-hero">
        <ArtistHeroSection />
      </ProfileScope>
      <ProfileScope id="artist-wave">
        <ArtistWaveSection />
      </ProfileScope>
      <ProfileScope id="artist-tabs-dock">
        <ArtistTabBar />
      </ProfileScope>
      <ProfileScope id="artist-tab-panel">
        <ArtistTabsPanel />
      </ProfileScope>
    </>
  );
});

let artistMountChain: Promise<unknown> = Promise.resolve();

function queueArtistMount(id: string | null) {
  artistMountChain = artistMountChain.then(() => rpc('ui.artist_mount', { id })).catch(() => {});
}

export const ArtistPage = memo(function ArtistPage({ id }: { id: string }) {
  const t = useT();
  const canBack = useCanGoBack();

  useEffect(() => {
    queueArtistMount(id);
  }, [id]);

  useEffect(
    () => () => {
      queueArtistMount(null);
    },
    [],
  );

  return (
    <section data-ui="page" data-page="artist" className="art-page">
      {canBack && (
        <div className="art-page__top" data-ui="back">
          <Button variant="ghost" size="sm" icon={<ArrowLeftIcon size={14} />} onClick={goBack}>
            {t('back')}
          </Button>
        </div>
      )}
      <ArtistGate />
    </section>
  );
});
