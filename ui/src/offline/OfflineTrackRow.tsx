import { memo, type PointerEvent as ReactPointerEvent, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import type { SelectionKey } from '../selection';
import {
  ArrowDownToLineIcon,
  DownloadedMark,
  DownloadIcon,
  formatTime,
  imageProxyUrl,
  PauseIcon,
  PlayIcon,
  RefreshIcon,
  TrackRating,
  TrashIcon,
  useFormatBytes,
} from '../ui';
import {
  OfflineActionButton,
  OfflineRowActions,
  OfflineRowArtwork,
  OfflineRowFrame,
  OfflineRowIndex,
  OfflineRowInfo,
} from './OfflineRowParts';
import { OfflineRowSubtitle } from './OfflineRowSubtitle';

export const OFFLINE_ROW_HEIGHT = 56;

export const OfflineTrackRow = memo(function OfflineTrackRow({
  urn,
  index,
  selectionKey,
  sortable,
  dragging = false,
  likesSection,
  onPointerDownRow,
}: {
  urn: string;
  index: number;
  selectionKey?: SelectionKey | null;
  sortable: boolean;
  dragging?: boolean;
  likesSection: boolean;
  onPointerDownRow?: (index: number, event: ReactPointerEvent<HTMLElement>) => void;
}) {
  const t = useT();
  const formatBytes = useFormatBytes();
  const item = useSlice(`offline_track:${urn}`, (v) => v);
  const playState = useSlice('player.now', (n) => (n?.track !== urn ? 0 : n.playing ? 2 : 1));
  const [saving, setSaving] = useState(false);

  const onPlay = useCallback(
    () => void rpc('ui.offline_play', { urn, shuffle: false }).catch(() => {}),
    [urn],
  );
  const onDownload = useCallback(
    () => void rpc('ui.offline_download_track', { urn }).catch(() => {}),
    [urn],
  );
  const onRefetch = useCallback(
    () => void rpc('ui.offline_refetch_track', { urn }).catch(() => {}),
    [urn],
  );
  const onRemove = useCallback(
    () => void rpc('ui.offline_remove_track', { urn }).catch(() => {}),
    [urn],
  );
  const onSave = useCallback(() => {
    if (saving) return;
    setSaving(true);
    void rpc('library.save_track_pick', { urn })
      .catch(() => {})
      .finally(() => setSaving(false));
  }, [saving, urn]);

  if (!item) return null;

  const active = playState > 0;
  const playing = playState === 2;
  const artwork = imageProxyUrl(item.artwork_raw ?? null, 't200x200');
  const cls = ['off-row', active && 'is-active', !item.cached && likesSection && 'is-dim']
    .filter(Boolean)
    .join(' ');
  const titleCls = ['off-row__title', active && 'is-current', item.stub && 'is-stub']
    .filter(Boolean)
    .join(' ');

  return (
    <OfflineRowFrame
      urn={urn}
      index={index}
      sortable={sortable}
      dragging={dragging}
      selectionKey={selectionKey}
      menuSurface="offline"
      className={cls}
      onPointerDownRow={onPointerDownRow}
    >
      {item.forging && (
        <>
          <span className="off-row__forge-bg" aria-hidden="true" />
          <span className="off-row__forge-bar" aria-hidden="true" />
          <span className="off-row__forge-sheen off-anim" aria-hidden="true" />
        </>
      )}

      <OfflineRowIndex index={index} sortable={sortable} />

      <div className="off-row__main">
        <OfflineRowArtwork
          src={artwork}
          label={item.cached ? t('offActPlay') : t('offActDownload')}
          onClick={item.cached ? onPlay : onDownload}
          overlay={
            item.cached ? (
              playing ? (
                <PauseIcon size={14} />
              ) : (
                <PlayIcon size={14} />
              )
            ) : (
              <ArrowDownToLineIcon size={14} />
            )
          }
        />

        <OfflineRowInfo title={item.title} titleClassName={titleCls}>
          <OfflineRowSubtitle
            urn={urn}
            artist={item.artist}
            artistRoute={
              item.artist_route ??
              (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null)
            }
            forging={item.forging}
          />
        </OfflineRowInfo>
        <DownloadedMark urn={urn} className="off-row__dl" />
      </div>

      <div className="off-row__stamps">
        <TrackRating rating={item.rating ?? null} hasVideo={item.has_video} />
        {item.stage === 'raw' && !item.forging && (
          <span className="off-stamp off-stamp--raw">RAW</span>
        )}
        {item.forging && <span className="off-stamp off-stamp--forge">{t('offStampForging')}</span>}
        {item.truncated && <span className="off-stamp off-stamp--cut">{t('offStampCut')}</span>}
        {!item.cached && likesSection && (
          <span className="off-stamp off-stamp--missing">{t('offStampMissing')}</span>
        )}
      </div>

      <div className="off-row__size">{item.cached ? formatBytes(item.bytes) : '—'}</div>
      <div className={item.truncated ? 'off-row__dur is-cut' : 'off-row__dur'}>
        {item.duration_ms > 0 ? formatTime(item.duration_ms / 1000) : '—'}
      </div>

      <OfflineRowActions>
        <OfflineActionButton
          tone="play"
          onClick={item.cached ? onPlay : onDownload}
          title={item.cached ? t('offActPlay') : t('offActDownload')}
          aria-label={item.cached ? t('offActPlay') : t('offActDownload')}
        >
          {item.cached ? (
            playing ? (
              <PauseIcon size={13} />
            ) : (
              <PlayIcon size={13} />
            )
          ) : (
            <ArrowDownToLineIcon size={13} />
          )}
        </OfflineActionButton>
        <OfflineActionButton
          onClick={onSave}
          disabled={saving || item.stub}
          title={t('offActSave')}
          aria-label={t('offActSave')}
        >
          <DownloadIcon size={13} />
        </OfflineActionButton>
        {item.cached && (
          <OfflineActionButton
            onClick={onRefetch}
            title={t('offActRefetch')}
            aria-label={t('offActRefetch')}
          >
            <RefreshIcon size={13} />
          </OfflineActionButton>
        )}
        {item.cached && (
          <OfflineActionButton
            tone="bad"
            onClick={onRemove}
            title={t('offRemoveCached')}
            aria-label={t('offRemoveCached')}
          >
            <TrashIcon size={13} />
          </OfflineActionButton>
        )}
      </OfflineRowActions>
    </OfflineRowFrame>
  );
});
