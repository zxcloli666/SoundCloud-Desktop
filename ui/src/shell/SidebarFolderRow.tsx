import { memo, useCallback, useState } from 'react';
import { rpc } from '../core';
import type { PinnedPlaylist, PlaylistFolder } from '../core/gen/rpc';
import { useT } from '../i18n';
import { NavLink } from '../router';
import {
  ChevronDownIcon,
  CloseIcon,
  FolderIcon,
  imageProxyUrl,
  MusicNoteIcon,
  PencilIcon,
  SafeImg,
  TrashIcon,
} from '../ui';

export const FolderBlock = memo(function FolderBlock({
  folder,
  playlistsByUrn,
  collapsed,
}: {
  folder: PlaylistFolder;
  playlistsByUrn: ReadonlyMap<string, PinnedPlaylist>;
  collapsed: boolean;
}) {
  const t = useT();
  const [renaming, setRenaming] = useState(false);
  const [draft, setDraft] = useState(folder.name);

  const commitRename = useCallback(() => {
    const next = draft.trim();
    setRenaming(false);
    if (!next || next === folder.name) return;
    void rpc('settings.desktop_folder_rename', { id: folder.id, name: next }).catch(() => {});
  }, [draft, folder.id, folder.name]);

  const items = folder.playlist_urns
    .map((urn) => playlistsByUrn.get(urn) ?? { urn, title: urn, artwork_url: null })
    .filter(Boolean);

  return (
    <div
      className="sh-folder"
      data-ui="sidebar-folder"
      data-collapsed={folder.collapsed ? 'true' : undefined}
    >
      <div className="sh-folder__head">
        {renaming && !collapsed ? (
          <div className="sh-folder__edit">
            <input
              type="text"
              value={draft}
              maxLength={48}
              className="sh-folder__input"
              onChange={(e) => setDraft(e.target.value)}
              onBlur={commitRename}
              onKeyDown={(e) => {
                if (e.key === 'Enter') commitRename();
                if (e.key === 'Escape') {
                  setDraft(folder.name);
                  setRenaming(false);
                }
              }}
            />
          </div>
        ) : (
          <button
            type="button"
            className="sh-row sh-row--sub sh-folder__btn"
            title={collapsed ? folder.name : undefined}
            aria-expanded={!folder.collapsed}
            onClick={() =>
              void rpc('settings.desktop_folder_toggle', { id: folder.id }).catch(() => {})
            }
          >
            <span className="sh-row__icon">
              <FolderIcon size={15} />
            </span>
            <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>
              {folder.name}
            </span>
            {!collapsed && (
              <span className={folder.collapsed ? 'sh-folder__chev' : 'sh-folder__chev is-open'}>
                <ChevronDownIcon size={12} />
              </span>
            )}
          </button>
        )}
        {!collapsed && !renaming && (
          <div className="sh-folder__acts">
            <button
              type="button"
              className="sh-folder__act"
              aria-label={t('folderRename')}
              title={t('folderRename')}
              onClick={() => {
                setDraft(folder.name);
                setRenaming(true);
              }}
            >
              <PencilIcon size={10} />
            </button>
            <button
              type="button"
              className="sh-folder__act is-danger"
              aria-label={t('folderDelete')}
              title={t('folderDelete')}
              onClick={() =>
                void rpc('settings.desktop_folder_delete', { id: folder.id }).catch(() => {})
              }
            >
              <TrashIcon size={10} />
            </button>
          </div>
        )}
      </div>

      {!folder.collapsed && !collapsed && (
        <div className="sh-folder__body">
          {items.length === 0 ? (
            <div className="sh-folder__empty">{t('folderEmpty')}</div>
          ) : (
            items.map((pl) => {
              const cover = imageProxyUrl(pl.artwork_url, 't200x200');
              return (
                <div key={pl.urn} className="sh-pin-wrap sh-folder__item">
                  <NavLink
                    to={`/playlist/${encodeURIComponent(pl.urn)}`}
                    exact
                    className="sh-row sh-row--sub"
                  >
                    <span className="sh-row__icon">
                      <SafeImg
                        src={cover}
                        alt=""
                        className="sh-pin-cover"
                        decoding="async"
                        loading="lazy"
                        fallback={<MusicNoteIcon size={14} />}
                      />
                    </span>
                    <span className="sh-row__label">{pl.title}</span>
                  </NavLink>
                  <button
                    type="button"
                    className="sh-pin-unpin"
                    aria-label={t('folderRemovePlaylist')}
                    title={t('folderRemovePlaylist')}
                    onClick={() =>
                      void rpc('settings.desktop_folder_assign', {
                        folder_id: null,
                        urn: pl.urn,
                      }).catch(() => {})
                    }
                  >
                    <CloseIcon size={10} />
                  </button>
                </div>
              );
            })
          )}
        </div>
      )}
    </div>
  );
});
