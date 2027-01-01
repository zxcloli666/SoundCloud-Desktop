import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { ChevronLeftIcon, PencilIcon, TrashIcon } from '../../ui';
import { LocalPlaylistCover } from './LocalPlaylistCover';
import { PlaylistNameInput } from './PlaylistNameInput';
import '../CollectionGrid.css';

const CONFIRM_MS = 4000;

export const LocalPlaylistHeader = memo(function LocalPlaylistHeader({
  playlistId,
  onBack,
}: {
  playlistId: string;
  onBack: () => void;
}) {
  const t = useT();
  const playlist = useSlice(`local_playlist:${playlistId}`, (p) => p);
  const [renaming, setRenaming] = useState(false);
  const [confirming, setConfirming] = useState(false);

  useEffect(() => {
    if (!confirming) return;
    const timer = window.setTimeout(() => setConfirming(false), CONFIRM_MS);
    return () => window.clearTimeout(timer);
  }, [confirming]);

  const onRename = useCallback(
    (title: string) => {
      setRenaming(false);
      void rpc('local.playlist_rename', { id: playlistId, title }).catch(() => {});
    },
    [playlistId],
  );

  const onDelete = useCallback(() => {
    if (!confirming) {
      setConfirming(true);
      return;
    }
    setConfirming(false);
    onBack();
    void rpc('local.playlist_delete', { id: playlistId }).catch(() => {});
  }, [confirming, onBack, playlistId]);

  if (!playlist) return null;

  return (
    <div className="off-chead">
      <button
        type="button"
        onClick={onBack}
        aria-label={t('back')}
        data-ui="back"
        className="off-chead__back"
      >
        <ChevronLeftIcon size={18} />
      </button>
      <LocalPlaylistCover covers={playlist.covers} variant="head" />
      <div className="off-chead__info">
        <div className="off-chead__kind">{t('locPlaylistKind')}</div>
        {renaming ? (
          <PlaylistNameInput
            initial={playlist.title}
            onCancel={() => setRenaming(false)}
            onSubmit={onRename}
          />
        ) : (
          <button type="button" onClick={() => setRenaming(true)} className="loc-pl-title">
            <span className="off-chead__title">{playlist.title}</span>
            <span className="loc-pl-title__edit">
              <PencilIcon size={13} />
            </span>
          </button>
        )}
        <div className="off-chead__sub">
          {t('locTracksCount', { count: playlist.track_count })} · {t('locOnThisDevice')}
        </div>
      </div>
      <button
        type="button"
        onClick={onDelete}
        className={confirming ? 'off-chead__rm is-confirm' : 'off-chead__rm'}
      >
        <TrashIcon size={13} />
        <span>{confirming ? t('locDeletePlaylistConfirm') : t('locDeletePlaylist')}</span>
      </button>
    </div>
  );
});
