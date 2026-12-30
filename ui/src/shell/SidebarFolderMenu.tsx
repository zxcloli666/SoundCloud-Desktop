import { memo, useRef, useState } from 'react';
import { rpc } from '../core';
import type { PlaylistFolder } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CheckIcon, FolderIcon, Menu, MenuItem } from '../ui';

export const FolderAssignMenu = memo(function FolderAssignMenu({
  urn,
  folders,
}: {
  urn: string;
  folders: ReadonlyArray<PlaylistFolder>;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  if (folders.length === 0) return null;
  const currentId = folders.find((f) => f.playlist_urns.includes(urn))?.id ?? null;

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        data-no-drag=""
        className="sh-pin-folder"
        aria-label={t('folderMoveTo')}
        title={t('folderMoveTo')}
        onClick={(e) => {
          e.stopPropagation();
          setOpen((v) => !v);
        }}
      >
        <FolderIcon size={11} />
      </button>
      <Menu
        open={open}
        anchorRef={btnRef}
        align="end"
        width={180}
        ariaLabel={t('folderMoveTo')}
        onClose={() => setOpen(false)}
      >
        {folders.map((folder) => {
          const active = folder.id === currentId;
          return (
            <MenuItem
              key={folder.id}
              label={folder.name}
              active={active}
              right={active ? <CheckIcon size={12} /> : undefined}
              onClick={() => {
                setOpen(false);
                void rpc('settings.desktop_folder_assign', {
                  folder_id: active ? null : folder.id,
                  urn,
                }).catch(() => {});
              }}
            />
          );
        })}
      </Menu>
    </>
  );
});
