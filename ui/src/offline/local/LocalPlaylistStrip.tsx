import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { PlusIcon } from '../../ui';
import { LocalPlaylistCover } from './LocalPlaylistCover';
import { PlaylistNameInput } from './PlaylistNameInput';

const NewPlaylistTile = memo(function NewPlaylistTile({
  onCreated,
}: {
  onCreated: (id: string) => void;
}) {
  const t = useT();
  const [editing, setEditing] = useState(false);

  const onSubmit = useCallback(
    (title: string) => {
      setEditing(false);
      void rpc('local.playlist_create', { title, track_ids: [] })
        .then((pl) => {
          if (pl?.id) onCreated(pl.id);
        })
        .catch(() => {});
    },
    [onCreated],
  );

  if (editing) {
    return (
      <div className="off-panel loc-tile is-edit">
        <PlaylistNameInput initial="" onCancel={() => setEditing(false)} onSubmit={onSubmit} />
      </div>
    );
  }

  return (
    <button type="button" onClick={() => setEditing(true)} className="off-panel loc-tile">
      <div className="loc-tile__plus">
        <PlusIcon size={24} />
      </div>
      <div className="loc-tile__name">{t('locNewPlaylist')}</div>
    </button>
  );
});

const PlaylistTile = memo(function PlaylistTile({
  id,
  onOpen,
}: {
  id: string;
  onOpen: (id: string) => void;
}) {
  const t = useT();
  const playlist = useSlice(`local_playlist:${id}`, (p) => p);
  if (!playlist) return null;

  return (
    <button type="button" onClick={() => onOpen(playlist.id)} className="off-panel loc-tile">
      <LocalPlaylistCover covers={playlist.covers} variant="tile" />
      <div>
        <div className="loc-tile__name">{playlist.title}</div>
        <div className="loc-tile__cnt">{t('locTracksCount', { count: playlist.track_count })}</div>
      </div>
    </button>
  );
});

export const LocalPlaylistStrip = memo(function LocalPlaylistStrip({
  playlistIds,
  onOpen,
}: {
  playlistIds: readonly string[];
  onOpen: (id: string) => void;
}) {
  const t = useT();
  return (
    <div>
      <div className="loc-strip__title">{t('locPlaylistsTitle')}</div>
      <div className="loc-strip__row">
        <NewPlaylistTile onCreated={onOpen} />
        {playlistIds.map((id) => (
          <PlaylistTile key={id} id={id} onOpen={onOpen} />
        ))}
      </div>
    </div>
  );
});
