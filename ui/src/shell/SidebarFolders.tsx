import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PinnedPlaylist, PlaylistFolder } from '../core/gen/rpc';
import { useT } from '../i18n';
import { PlusIcon } from '../ui';
import { FolderBlock } from './SidebarFolderRow';
import './SidebarFolders.css';

export { FolderAssignMenu } from './SidebarFolderMenu';

const EMPTY_FOLDERS: PlaylistFolder[] = [];

export const SidebarFolders = memo(function SidebarFolders({
  collapsed,
  playlists,
}: {
  collapsed: boolean;
  playlists: ReadonlyArray<PinnedPlaylist>;
}) {
  const t = useT();
  const folders = useSlice('settings.desktop', (s) => s?.playlist_folders ?? EMPTY_FOLDERS);
  const [creating, setCreating] = useState(false);
  const [name, setName] = useState('');

  const byUrn = new Map<string, PinnedPlaylist>();
  for (const pl of playlists) byUrn.set(pl.urn, pl);

  const createFolder = useCallback(() => {
    const trimmed = name.trim();
    setCreating(false);
    setName('');
    if (!trimmed) return;
    void rpc('settings.desktop_folder_create', { name: trimmed }).catch(() => {});
  }, [name]);

  if (folders.length === 0 && playlists.length === 0 && !creating) return null;

  return (
    <div className="sh-folders" data-ui="sidebar-folders">
      {!collapsed && (
        <div className="sh-folders__bar">
          <span className="sh-folders__title">{t('folderSectionTitle')}</span>
          <button
            type="button"
            className="sh-folders__add"
            aria-label={t('folderCreate')}
            title={t('folderCreate')}
            onClick={() => setCreating((v) => !v)}
          >
            <PlusIcon size={11} />
          </button>
        </div>
      )}
      {creating && !collapsed && (
        <div className="sh-folder__edit">
          <input
            type="text"
            value={name}
            maxLength={48}
            placeholder={t('folderNamePlaceholder')}
            className="sh-folder__input"
            onChange={(e) => setName(e.target.value)}
            onBlur={createFolder}
            onKeyDown={(e) => {
              if (e.key === 'Enter') createFolder();
              if (e.key === 'Escape') {
                setName('');
                setCreating(false);
              }
            }}
          />
        </div>
      )}
      {folders.map((folder) => (
        <FolderBlock key={folder.id} folder={folder} playlistsByUrn={byUrn} collapsed={collapsed} />
      ))}
    </div>
  );
});
