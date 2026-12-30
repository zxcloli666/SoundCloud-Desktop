import { memo, type PointerEvent as ReactPointerEvent, useCallback } from 'react';
import { rpc, useCapabilities, useSlice } from '../../core';
import { useT } from '../../i18n';
import {
  FolderIcon,
  formatTime,
  imageProxyUrl,
  ListStartIcon,
  PauseIcon,
  PlayIcon,
  TrashIcon,
  TriangleAlertIcon,
  useFormatBytes,
} from '../../ui';
import {
  OfflineActionButton,
  OfflineRowActions,
  OfflineRowArtwork,
  OfflineRowFrame,
  OfflineRowIndex,
  OfflineRowInfo,
} from '../OfflineRowParts';
import { AddToLocalPlaylist } from './AddToLocalPlaylist';

export const LOCAL_ROW_HEIGHT = 56;

export const LocalTrackRow = memo(function LocalTrackRow({
  urn,
  index,
  sortable,
  dragging = false,
  playlistId,
  onPointerDownRow,
}: {
  urn: string;
  index: number;
  sortable: boolean;
  dragging?: boolean;
  playlistId: string | null;
  onPointerDownRow?: (index: number, event: ReactPointerEvent<HTMLElement>) => void;
}) {
  const t = useT();
  const caps = useCapabilities();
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
    <OfflineRowFrame
      urn={urn}
      index={index}
      sortable={sortable}
      dragging={dragging}
      menuSurface="offline"
      className={cls}
      onPointerDownRow={onPointerDownRow}
    >
      <OfflineRowIndex index={index} sortable={sortable} />

      <div className="off-row__main">
        <OfflineRowArtwork
          src={cover}
          label={t('offActPlay')}
          onClick={onPlay}
          disabled={item.missing}
          fallback={item.missing ? <TriangleAlertIcon size={15} /> : undefined}
          overlay={
            item.missing ? undefined : playing ? <PauseIcon size={14} /> : <PlayIcon size={14} />
          }
        />

        <OfflineRowInfo title={title} titleClassName={titleCls}>
          <p className="off-row__sub">{sub}</p>
        </OfflineRowInfo>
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

      <OfflineRowActions>
        {!item.missing && (
          <OfflineActionButton
            tone="play"
            onClick={onPlay}
            title={t('offActPlay')}
            aria-label={t('offActPlay')}
          >
            {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
          </OfflineActionButton>
        )}
        {!item.missing && (
          <OfflineActionButton
            onClick={onPlayNext}
            title={t('locPlayNext')}
            aria-label={t('locPlayNext')}
          >
            <ListStartIcon size={13} />
          </OfflineActionButton>
        )}
        <AddToLocalPlaylist trackId={item.id} />
        {caps.file_reveal && (
          <OfflineActionButton
            onClick={onReveal}
            title={t('locShowInFolder')}
            aria-label={t('locShowInFolder')}
          >
            <FolderIcon size={13} />
          </OfflineActionButton>
        )}
        <OfflineActionButton
          tone="bad"
          onClick={onRemove}
          title={playlistId ? t('locRemoveFromPlaylist') : t('locRemoveFromLibrary')}
          aria-label={playlistId ? t('locRemoveFromPlaylist') : t('locRemoveFromLibrary')}
        >
          <TrashIcon size={13} />
        </OfflineActionButton>
      </OfflineRowActions>
    </OfflineRowFrame>
  );
});
