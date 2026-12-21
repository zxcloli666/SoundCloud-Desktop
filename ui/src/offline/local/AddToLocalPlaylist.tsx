import { memo, useCallback, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import {
  CheckIcon,
  ListMusicIcon,
  Menu,
  MenuItem,
  MenuSeparator,
  PlaylistAddIcon,
  PlusIcon,
} from '../../ui';
import { PlaylistNameInput } from './PlaylistNameInput';

const EMPTY_IDS: readonly string[] = [];

const PlaylistMenuRow = memo(function PlaylistMenuRow({
  playlistId,
  trackId,
  onDone,
}: {
  playlistId: string;
  trackId: string;
  onDone: () => void;
}) {
  const playlist = useSlice(`local_playlist:${playlistId}`, (p) => p);
  const onClick = useCallback(() => {
    void rpc('local.playlist_add', { id: playlistId, track_ids: [trackId] }).catch(() => {});
    onDone();
  }, [onDone, playlistId, trackId]);

  if (!playlist) return null;
  const has = playlist.track_ids.includes(trackId);
  return (
    <MenuItem
      icon={<ListMusicIcon size={13} />}
      label={playlist.title}
      active={has}
      right={has ? <CheckIcon size={12} /> : undefined}
      onClick={onClick}
    />
  );
});

export const AddToLocalPlaylist = memo(function AddToLocalPlaylist({
  trackId,
}: {
  trackId: string;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const [creating, setCreating] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const playlistIds = useSlice('local.library', (l) => l?.playlist_ids ?? EMPTY_IDS);

  const close = useCallback(() => {
    setOpen(false);
    setCreating(false);
  }, []);

  const onCreate = useCallback(
    (title: string) => {
      void rpc('local.playlist_create', { title, track_ids: [trackId] }).catch(() => {});
      close();
    },
    [close, trackId],
  );

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        onClick={() => setOpen((v) => !v)}
        title={t('locAddToPlaylist')}
        aria-label={t('locAddToPlaylist')}
        className="off-act"
      >
        <PlaylistAddIcon size={13} />
      </button>
      <Menu
        open={open}
        anchorRef={btnRef}
        align="end"
        width={220}
        ariaLabel={t('locAddToPlaylist')}
        onClose={close}
      >
        {playlistIds.map((pid) => (
          <PlaylistMenuRow key={pid} playlistId={pid} trackId={trackId} onDone={close} />
        ))}
        {playlistIds.length > 0 && <MenuSeparator />}
        {creating ? (
          <div className="loc-menu-create">
            <PlaylistNameInput initial="" onCancel={() => setCreating(false)} onSubmit={onCreate} />
          </div>
        ) : (
          <MenuItem
            icon={<PlusIcon size={13} />}
            label={t('locNewPlaylist')}
            onClick={() => setCreating(true)}
          />
        )}
      </Menu>
    </>
  );
});
