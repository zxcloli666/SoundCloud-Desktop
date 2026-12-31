import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type {
  ExportEffects,
  ExportFormat,
  LibraryCollectionView,
  LibrarySection,
} from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import * as store from '../core/store';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import { Chip, ExportPopover, FolderInputIcon, RotateCcwIcon } from '../ui';
import { DislikesTab } from './DislikesTab';
import { HistoryTab } from './HistoryTab';
import { ProfileGate } from './LibraryNotices';
import { LibrarySubHeader } from './LibrarySubHeader';
import { LikesSortMenu, ResetOrderDialog } from './LikesSortMenu';
import { LikesTab } from './LikesTab';
import { FollowingTab, PlaylistsTab } from './PlaylistsTab';
import { StatsView } from './StatsView';
import { SuperlikesTab } from './SuperlikesTab';
import './LibraryCollectionPage.css';

const VALID_SECTIONS: ReadonlyArray<LibrarySection> = [
  'likes',
  'playlists',
  'following',
  'history',
  'stats',
  'dislikes',
  'superlikes',
];

const TITLE_KEY: Record<LibrarySection, MessageKey> = {
  likes: 'libLikedTracks',
  playlists: 'quickPlaylists',
  following: 'quickFollowing',
  history: 'quickHistory',
  stats: 'libStatsTitle',
  dislikes: 'libDislikesTitle',
  superlikes: 'quickSuperlikes',
};

function parseSection(raw: string): LibrarySection | null {
  return VALID_SECTIONS.includes(raw as LibrarySection) ? (raw as LibrarySection) : null;
}

const SuperlikesResetAction = memo(function SuperlikesResetAction({
  online,
  total,
}: {
  online: boolean;
  total: number;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  if (!online || total <= 1) return null;

  return (
    <>
      <Chip
        icon={<RotateCcwIcon size={13} />}
        label={t('libResetOrder')}
        onClick={() => setOpen(true)}
      />
      <ResetOrderDialog open={open} section="superlikes" onClose={() => setOpen(false)} />
    </>
  );
});

const ExportLikesAction = memo(function ExportLikesAction({ total }: { total: number }) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const onExport = useCallback(
    (format: ExportFormat, effects?: ExportEffects) => {
      void rpc('ui.library_export_likes', {
        format,
        effects,
        dialog: { title: t('savePickFolder') },
      }).catch(() => {});
    },
    [t],
  );
  if (total <= 0) return null;
  return (
    <>
      <button
        ref={btnRef}
        type="button"
        className="ui-chip"
        data-ui="export-likes-btn"
        onClick={() => setOpen((v) => !v)}
      >
        <FolderInputIcon size={13} />
        <span>{t('exportLikesBtn')}</span>
      </button>
      <ExportPopover
        open={open}
        anchorRef={btnRef}
        title={t('exportLikesBtn')}
        onClose={() => setOpen(false)}
        onExport={onExport}
      />
    </>
  );
});

const CollectionHeader = memo(function CollectionHeader({ section }: { section: LibrarySection }) {
  const t = useT();
  const total = useSlice('ui.library_collection', (c) => (c?.section === section ? c.total : null));
  const sort = useSlice('ui.library_collection', (c) =>
    c?.section === section ? c.sort : 'default',
  );
  const online = useSlice('ui.library_collection', (c) => c?.online ?? true);
  const filterable = section !== 'history' && section !== 'stats';

  return (
    <ProfileScope id="library-header">
      <LibrarySubHeader
        section={section}
        title={t(TITLE_KEY[section])}
        count={total}
        filterable={filterable}
        actions={
          section === 'likes' ? (
            <>
              <ExportLikesAction total={total ?? 0} />
              <LikesSortMenu sort={sort} online={online} />
            </>
          ) : section === 'superlikes' ? (
            <SuperlikesResetAction online={online} total={total ?? 0} />
          ) : undefined
        }
      />
    </ProfileScope>
  );
});

export const LibraryCollectionPage = memo(function LibraryCollectionPage({
  section: rawSection,
}: {
  section: string;
}) {
  const section = parseSection(rawSection);
  const hasUser = useSlice('ui.library_layout', (l) => Boolean(l?.username));

  useEffect(() => {
    if (!section) {
      navigate('/library', true);
      return;
    }
    const existing = store.get('ui.library_collection') as LibraryCollectionView | undefined;
    if (existing?.section === section && existing.tracks.length > 0) {
      let raf2 = 0;
      let timer: ReturnType<typeof setTimeout> | null = null;
      const raf1 = requestAnimationFrame(() => {
        raf2 = requestAnimationFrame(() => {
          timer = setTimeout(() => {
            void rpc('ui.library_mount', { mode: 'collection', section }).catch(() => {});
          }, 50);
        });
      });
      return () => {
        cancelAnimationFrame(raf1);
        if (raf2 !== 0) cancelAnimationFrame(raf2);
        if (timer !== null) clearTimeout(timer);
      };
    }
    void rpc('ui.library_mount', { mode: 'collection', section }).catch(() => {});
  }, [section]);

  useEffect(() => {
    return () => {
      void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
      void rpc('ui.library_mount', { mode: 'none' }).catch(() => {});
    };
  }, []);

  if (!section) return null;

  const pageAttr = section === 'history' ? 'history' : 'library';

  return (
    <ProfileScope id="library-collection-page">
      <div data-ui="page" data-page={pageAttr} className="lib-col-page">
        <div className="lib-col-inner">
          {!hasUser ? (
            <ProfileGate />
          ) : (
            <>
              <CollectionHeader section={section} />
              <ProfileScope id="library-list">
                {section === 'likes' && <LikesTab />}
                {section === 'superlikes' && <SuperlikesTab />}
                {section === 'playlists' && <PlaylistsTab />}
                {section === 'following' && <FollowingTab />}
                {section === 'history' && <HistoryTab />}
                {section === 'dislikes' && <DislikesTab />}
                {section === 'stats' && <StatsView />}
              </ProfileScope>
            </>
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
