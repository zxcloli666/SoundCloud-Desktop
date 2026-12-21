import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { OfflineSection } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { Button, RefreshIcon } from '../ui';
import { CollectionGrid } from './CollectionGrid';
import { CollectionHeader } from './CollectionHeader';
import { ForgeModule } from './ForgeModule';
import { LocalSection } from './local/LocalSection';
import { OfflineHead } from './OfflineHead';
import { OfflineToolbar } from './OfflineToolbar';
import { OfflineTrackList } from './OfflineTrackList';
import { StorageModule } from './StorageModule';
import './OfflinePage.css';

export type OfflinePageProps = {
  initialSection?: OfflineSection;
  initialScope?: string;
};

const OfflineErrorBanner = memo(function OfflineErrorBanner() {
  const t = useT();
  const error = useSlice('ui.offline_head', (h) => h?.error ?? null);
  if (!error) return null;

  const text = error === 'clear_cache_failed' ? t('offErrorClearCache') : t('offErrorLoad');

  return (
    <div className="off-empty-box">
      <p>{text}</p>
      <Button
        variant="ghost"
        size="sm"
        icon={<RefreshIcon size={13} />}
        onClick={() => void rpc('ui.offline_refresh').catch(() => {})}
      >
        {t('retry')}
      </Button>
    </div>
  );
});

const OfflineBody = memo(function OfflineBody() {
  const section = useSlice('ui.offline_toolbar', (t) => t?.section ?? 'likes');
  const openScope = useSlice('ui.offline_collections', (c) => c?.open_scope ?? null);

  if (section === 'local') return <LocalSection />;
  if (section === 'playlists' && !openScope) return <CollectionGrid />;

  return (
    <>
      {section === 'playlists' && openScope && <CollectionHeader />}
      <OfflineTrackList />
    </>
  );
});

export const OfflinePage = memo(function OfflinePage({
  initialSection,
  initialScope,
}: OfflinePageProps) {
  useEffect(() => {
    return () => {
      void rpc('ui.offline_mount', { active: false }).catch(() => {});
    };
  }, []);

  useEffect(() => {
    void rpc('ui.offline_mount', {
      active: true,
      section: initialSection,
      collection: initialScope,
    }).catch(() => {});
  }, [initialSection, initialScope]);

  return (
    <ProfileScope id="offline-page">
      <section data-ui="page" data-page="offline" className="off-page">
        <div className="off-inner">
          <ProfileScope id="offline-head">
            <OfflineHead />
          </ProfileScope>

          <OfflineErrorBanner />

          <section className="off-panel off-hero-panel">
            <ProfileScope id="offline-forge">
              <ForgeModule />
            </ProfileScope>
            <div className="off-hero-divider" />
            <ProfileScope id="offline-storage">
              <StorageModule />
            </ProfileScope>
          </section>

          <ProfileScope id="offline-toolbar">
            <OfflineToolbar />
          </ProfileScope>

          <OfflineBody />
        </div>
      </section>
    </ProfileScope>
  );
});
