import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { MobileOfflineList } from '../offline/MobileOfflineList';
import { Segmented, Skeleton } from '../ui';
import { HistoryTab } from './HistoryTab';
import { ProfileGate } from './LibraryNotices';
import { LikesTab } from './LikesTab';
import { PlaylistsTab } from './PlaylistsTab';
import { SoundPrintMasthead } from './SoundPrintMasthead';
import './MobileLibraryPage.css';

type MobileLibraryTab = 'likes' | 'playlists' | 'history' | 'offline';

const TABS: ReadonlyArray<{ id: MobileLibraryTab; label: MessageKey }> = [
  { id: 'likes', label: 'quickLikes' },
  { id: 'playlists', label: 'quickPlaylists' },
  { id: 'history', label: 'quickHistory' },
  { id: 'offline', label: 'navOffline' },
];

const STORAGE_KEY = 'scd.mobile_library_tab';

function isTab(value: string | null): value is MobileLibraryTab {
  return value === 'likes' || value === 'playlists' || value === 'history' || value === 'offline';
}

function readTab(): MobileLibraryTab {
  if (typeof window === 'undefined') return 'likes';
  try {
    const stored = window.localStorage.getItem(STORAGE_KEY);
    return isTab(stored) ? stored : 'likes';
  } catch {
    return 'likes';
  }
}

function storeTab(tab: MobileLibraryTab) {
  try {
    window.localStorage.setItem(STORAGE_KEY, tab);
  } catch {
    // storage can be unavailable in locked-down webviews
  }
}

const LibraryTabSkeleton = memo(function LibraryTabSkeleton() {
  return (
    <div data-ui="mobile-library-loading" className="mlib-skel" aria-hidden="true">
      {Array.from({ length: 6 }, (_, i) => (
        <Skeleton key={i} height={58} radius={14} />
      ))}
    </div>
  );
});

const OfflineLibraryTab = memo(function OfflineLibraryTab() {
  useEffect(() => {
    void rpc('ui.offline_mount', { active: true, section: 'downloaded' }).catch(() => {});
    return () => {
      void rpc('ui.offline_mount', { active: false }).catch(() => {});
    };
  }, []);

  return <MobileOfflineList />;
});

const CollectionLibraryTab = memo(function CollectionLibraryTab({
  section,
  ready,
}: {
  section: Exclude<MobileLibraryTab, 'offline'>;
  ready: boolean;
}) {
  const current = useSlice('ui.library_collection', (c) => c?.section ?? null);
  if (!ready || current !== section) return <LibraryTabSkeleton />;
  if (section === 'likes') return <LikesTab />;
  if (section === 'playlists') return <PlaylistsTab />;
  return <HistoryTab />;
});

export const MobileLibraryPage = memo(function MobileLibraryPage() {
  const t = useT();
  const hasUser = useSlice('ui.library_layout', (l) => Boolean(l?.username));
  const [tab, setTab] = useState<MobileLibraryTab>(readTab);
  const [readyTab, setReadyTab] = useState<MobileLibraryTab | null>(null);

  useEffect(() => {
    if (tab === 'offline') {
      setReadyTab(null);
      void rpc('ui.library_mount', { mode: 'none' }).catch(() => {});
      return;
    }
    setReadyTab(null);
    let alive = true;
    void rpc('ui.library_mount', { mode: 'collection', section: tab })
      .catch(() => {})
      .finally(() => {
        if (alive) setReadyTab(tab);
      });
    return () => {
      alive = false;
    };
  }, [tab]);

  useEffect(() => {
    return () => {
      void rpc('ui.library_mount', { mode: 'none' }).catch(() => {});
    };
  }, []);

  const onPick = useCallback((next: MobileLibraryTab) => {
    storeTab(next);
    setTab(next);
  }, []);

  return (
    <ProfileScope id="library-page">
      <div data-ui="page" data-page="library" className="lib-page mlib-page">
        <div className="lib-inner mlib-inner">
          {!hasUser ? (
            <ProfileGate />
          ) : (
            <>
              <ProfileScope id="library-masthead">
                <SoundPrintMasthead showSoundprint={false} />
              </ProfileScope>

              <div data-ui="mobile-library-toolbar" className="mlib-toolbar">
                <Segmented
                  options={TABS.map((item) => ({ value: item.id, label: t(item.label) }))}
                  value={tab}
                  onChange={onPick}
                  ariaLabel={t('navLibrary')}
                  className="mlib-seg"
                />
              </div>

              <div data-ui="mobile-library-list" className="mlib-list">
                {tab === 'offline' ? (
                  <OfflineLibraryTab />
                ) : (
                  <CollectionLibraryTab section={tab} ready={readyTab === tab} />
                )}
              </div>
            </>
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
