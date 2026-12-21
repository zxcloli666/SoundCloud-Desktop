import { memo, useCallback, useEffect } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { LocalImportPanel } from './LocalImportPanel';
import { LocalPlaylistHeader } from './LocalPlaylistHeader';
import { LocalPlaylistStrip } from './LocalPlaylistStrip';
import { LocalTrackList } from './LocalTrackList';
import './LocalSection.css';
import './LocalParts.css';

const EMPTY_FOLDERS: never[] = [];
const EMPTY_IDS: never[] = [];

export const LocalSection = memo(function LocalSection() {
  const t = useT();
  const count = useSlice('local.library', (l) => l?.count ?? 0);
  const totalBytes = useSlice('local.library', (l) => l?.total_bytes ?? 0);
  const folders = useSlice('local.library', (l) => l?.folders ?? EMPTY_FOLDERS);
  const playlistIds = useSlice('local.library', (l) => l?.playlist_ids ?? EMPTY_IDS);

  const items = useSlice('local.view', (v) => v?.items ?? EMPTY_IDS);
  const sortable = useSlice('local.view', (v) => v?.sortable ?? false);
  const query = useSlice('local.view', (v) => v?.query ?? '');
  const playlistId = useSlice('local.view', (v) => v?.playlist_id ?? null);

  useEffect(() => {
    void rpc('local.check_missing').catch(() => {});
  }, []);

  const onOpenPlaylist = useCallback((id: string) => {
    void rpc('local.open_playlist', { id }).catch(() => {});
  }, []);

  const onClosePlaylist = useCallback(() => {
    void rpc('local.open_playlist', { id: undefined }).catch(() => {});
  }, []);

  const emptyLabel = query.trim()
    ? t('offSearchEmpty')
    : playlistId
      ? t('locPlaylistEmpty')
      : t('locEmpty');

  return (
    <ProfileScope id="local-section">
      <div className="loc-sec">
        {!playlistId && (
          <LocalImportPanel count={count} totalBytes={totalBytes} folders={folders} />
        )}
        {playlistId ? (
          <LocalPlaylistHeader playlistId={playlistId} onBack={onClosePlaylist} />
        ) : (
          (count > 0 || playlistIds.length > 0) && (
            <LocalPlaylistStrip playlistIds={playlistIds} onOpen={onOpenPlaylist} />
          )
        )}
        <LocalTrackList
          items={items}
          sortable={sortable}
          playlistId={playlistId}
          emptyLabel={emptyLabel}
        />
      </div>
    </ProfileScope>
  );
});
