import { type DragEvent, memo, useCallback } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { openTrackMenu } from '../../menu';
import {
  FolderIcon,
  formatTime,
  GripIcon,
  imageProxyUrl,
  ListStartIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
  TrashIcon,
  TriangleAlertIcon,
  useFormatBytes,
} from '../../ui';
import { AddToLocalPlaylist } from './AddToLocalPlaylist';

export const LOCAL_ROW_HEIGHT = 56;

export const LocalTrackRow = memo(function LocalTrackRow({
  urn,
  index,
  sortable,
  playlistId,
  onDragStartIndex,
  onDropAtIndex,
}: {
  urn: string;
  index: number;
  sortable: boolean;
  playlistId: string | null;
  onDragStartIndex?: (index: number) => void;
  onDropAtIndex?: (index: number) => void;
}) {
  const t = useT();
  const formatBytes = useFormatBytes();
  const item = useSlice(`local_track:${urn}`, (v) => v);
  const playState = useSlice('player.now', (n) => (n?.track !== urn ? 0 : n.playing ? 2 : 1));

  const id = item?.id ?? '';

  const onPlay = useCallback(() => {
    if (!id) return;
    void rpc('local.play', {
      id,
      scope: playlistId ? 'playlist' : 'view',
      playlist_id: playlistId ?? undefined,
      shuffle: false,
    }).catch(() => {});
  }, [id, playlistId]);

  const onPlayNext = useCallback(() => {
    if (!id) return;
    void rpc('local.play_next', { ids: [id] }).catch(() => {});
  }, [id]);

  const onReveal = useCallback(() => {
    if (!id) return;
    void rpc('local.reveal', { id }).catch(() => {});
  }, [id]);

  const onRemove = useCallback(() => {
    if (!id) return;
    if (playlistId) {
      void rpc('local.playlist_remove', { id: playlistId, track_ids: [id] }).catch(() => {});
    } else {
      void rpc('local.remove_tracks', { ids: [id] }).catch(() => {});
    }
  }, [id, playlistId]);

  const onDragStart = useCallback(
    (e: DragEvent) => {
      if (!sortable || !onDragStartIndex) return;
      e.dataTransfer.effectAllowed = 'move';
      e.dataTransfer.setData('text/plain', String(index));
      onDragStartIndex(index);
    },
    [index, onDragStartIndex, sortable],
  );

  const onDragOver = useCallback(
    (e: DragEvent) => {
      if (!sortable) return;
      e.preventDefault();
      e.dataTransfer.dropEffect = 'move';
    },
    [sortable],
  );

  const onDrop = useCallback(
    (e: DragEvent) => {
      if (!sortable || !onDropAtIndex) return;
      e.preventDefault();
      onDropAtIndex(index);
    },
    [index, onDropAtIndex, sortable],
  );

  if (!item) return null;

  const active = playState > 0;
  const playing = playState === 2;
  const cover = imageProxyUrl(item.track.artwork_url);
  const title = item.track.title.trim() || item.file_name;
  const sub = item.missing
    ? t('locFileMissing')
    : [item.artist, item.album].filter(Boolean).join(' · ') || item.file_name;
  const durationMs = item.duration_ms ?? item.track.duration ?? 0;

  const cls = ['off-row', active && 'is-active', item.missing && 'is-dim']
    .filter(Boolean)
    .join(' ');
  const titleCls = ['off-row__title', active && 'is-current'].filter(Boolean).join(' ');

  return (
    <ProfileScope id="local-track-row">
      <div
        data-ui="track-row"
        data-active={active ? 'true' : undefined}
        draggable={sortable}
        data-drag-ignore-controls=""
        onContextMenu={(e) => openTrackMenu(e, { urn, surface: 'offline' })}
        onDragStart={onDragStart}
        onDragOver={onDragOver}
        onDrop={onDrop}
        className={cls}
      >
        <div className={sortable ? 'off-row__idx is-grab' : 'off-row__idx'}>
          <span className="off-row__num">{index + 1}</span>
          {sortable && (
            <span className="off-row__grip" aria-hidden="true">
              <GripIcon size={13} />
            </span>
          )}
        </div>

        <div className="off-row__main">
          <button
            type="button"
            disabled={item.missing}
            onClick={onPlay}
            aria-label={t('offActPlay')}
            className="off-row__art"
          >
            <SafeImg
              data-ui="artwork"
              src={cover}
              alt=""
              loading="lazy"
              decoding="async"
              className="off-row__art-img"
              fallback={
                <span className="off-row__art-fallback">
                  {item.missing ? <TriangleAlertIcon size={15} /> : <MusicNoteIcon size={15} />}
                </span>
              }
            />
            {!item.missing && (
              <span className="off-row__art-ov">
                {playing ? <PauseIcon size={14} /> : <PlayIcon size={14} />}
              </span>
            )}
          </button>

          <div className="off-row__info">
            <p data-ui="track-title" className={titleCls}>
              {title}
            </p>
            <p className="off-row__sub">{sub}</p>
          </div>
        </div>

        <div className="off-row__stamps">
          {item.missing ? (
            <span className="off-stamp off-stamp--cut">{t('locStampMissing')}</span>
          ) : (
            <span className="loc-fmt">{item.format}</span>
          )}
        </div>

        <div className="off-row__size">{item.bytes > 0 ? formatBytes(item.bytes) : '—'}</div>
        <div className="off-row__dur">{durationMs > 0 ? formatTime(durationMs / 1000) : '—'}</div>

        <div className="off-row__acts">
          {!item.missing && (
            <button
              type="button"
              onClick={onPlay}
              title={t('offActPlay')}
              aria-label={t('offActPlay')}
              className="off-act off-act--play"
            >
              {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
            </button>
          )}
          {!item.missing && (
            <button
              type="button"
              onClick={onPlayNext}
              title={t('locPlayNext')}
              aria-label={t('locPlayNext')}
              className="off-act"
            >
              <ListStartIcon size={13} />
            </button>
          )}
          <AddToLocalPlaylist trackId={item.id} />
          <button
            type="button"
            onClick={onReveal}
            title={t('locShowInFolder')}
            aria-label={t('locShowInFolder')}
            className="off-act"
          >
            <FolderIcon size={13} />
          </button>
          <button
            type="button"
            onClick={onRemove}
            title={playlistId ? t('locRemoveFromPlaylist') : t('locRemoveFromLibrary')}
            aria-label={playlistId ? t('locRemoveFromPlaylist') : t('locRemoveFromLibrary')}
            className="off-act off-act--bad"
          >
            <TrashIcon size={13} />
          </button>
        </div>
      </div>
    </ProfileScope>
  );
});
