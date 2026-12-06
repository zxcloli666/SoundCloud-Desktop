import { type DragEvent, memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  ArrowDownToLineIcon,
  DownloadIcon,
  formatBytes,
  formatTime,
  GripIcon,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  RefreshIcon,
  TrackRating,
  TrashIcon,
} from '../ui';

export const OFFLINE_ROW_HEIGHT = 56;

const OfflineRowSubtitle = memo(function OfflineRowSubtitle({
  urn,
  artist,
  artistUrn,
  forging,
}: {
  urn: string;
  artist: string;
  artistUrn: string | null;
  forging: boolean;
}) {
  const t = useT();
  const progress = useSlice(`download:${urn}`, (d) => d?.progress ?? null);

  if (progress !== null) {
    return (
      <div className="off-row__dl-bar">
        <span className="off-row__dl-fill" style={{ transform: `scaleX(${progress})` }} />
      </div>
    );
  }
  if (forging) return <p className="off-row__sub is-forging">{t('offRowForging')}</p>;
  return (
    <p className="off-row__sub">
      {artistUrn ? (
        <button
          type="button"
          onClick={() => navigate(`/user/${encodeURIComponent(artistUrn)}`)}
          className="off-row__artist-btn"
        >
          {artist}
        </button>
      ) : (
        artist
      )}
    </p>
  );
});

export const OfflineTrackRow = memo(function OfflineTrackRow({
  urn,
  index,
  sortable,
  likesSection,
  onDragStartIndex,
  onDropAtIndex,
}: {
  urn: string;
  index: number;
  sortable: boolean;
  likesSection: boolean;
  onDragStartIndex?: (index: number) => void;
  onDropAtIndex?: (index: number) => void;
}) {
  const t = useT();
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
  const artwork = imageProxyUrl(item.artworkRaw ?? null, 't200x200');
  const cls = ['off-row', active && 'is-active', !item.cached && likesSection && 'is-dim']
    .filter(Boolean)
    .join(' ');
  const titleCls = ['off-row__title', active && 'is-current', item.stub && 'is-stub']
    .filter(Boolean)
    .join(' ');

  return (
    <ProfileScope id="offline-track-row">
      <div
        data-ui="track-row"
        data-active={active ? 'true' : undefined}
        draggable={sortable}
        onDragStart={onDragStart}
        onDragOver={onDragOver}
        onDrop={onDrop}
        className={cls}
      >
        {item.forging && (
          <>
            <span className="off-row__forge-bg" aria-hidden="true" />
            <span className="off-row__forge-bar" aria-hidden="true" />
            <span className="off-row__forge-sheen off-anim" aria-hidden="true" />
          </>
        )}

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
            onClick={item.cached ? onPlay : onDownload}
            aria-label={item.cached ? t('offActPlay') : t('offActDownload')}
            className="off-row__art"
          >
            {artwork ? (
              <img
                data-ui="artwork"
                src={artwork}
                alt=""
                loading="lazy"
                decoding="async"
                className="off-row__art-img"
              />
            ) : (
              <span className="off-row__art-fallback">
                <MusicNoteIcon size={15} />
              </span>
            )}
            <span className="off-row__art-ov">
              {item.cached ? (
                playing ? (
                  <PauseIcon size={14} />
                ) : (
                  <PlayIcon size={14} />
                )
              ) : (
                <ArrowDownToLineIcon size={14} />
              )}
            </span>
          </button>

          <div className="off-row__info">
            <p data-ui="track-title" className={titleCls}>
              {item.title}
            </p>
            <OfflineRowSubtitle
              urn={urn}
              artist={item.artist}
              artistUrn={item.artistUrn ?? null}
              forging={item.forging}
            />
          </div>
        </div>

        <div className="off-row__stamps">
          <TrackRating rating={item.rating ?? null} hasVideo={item.hasVideo} />
          {item.stage === 'raw' && !item.forging && (
            <span className="off-stamp off-stamp--raw">RAW</span>
          )}
          {item.forging && (
            <span className="off-stamp off-stamp--forge">{t('offStampForging')}</span>
          )}
          {item.truncated && <span className="off-stamp off-stamp--cut">{t('offStampCut')}</span>}
          {!item.cached && likesSection && (
            <span className="off-stamp off-stamp--missing">{t('offStampMissing')}</span>
          )}
        </div>

        <div className="off-row__size">{item.cached ? formatBytes(item.bytes) : '—'}</div>
        <div className={item.truncated ? 'off-row__dur is-cut' : 'off-row__dur'}>
          {item.durationMs > 0 ? formatTime(item.durationMs / 1000) : '—'}
        </div>

        <div className="off-row__acts">
          <button
            type="button"
            onClick={item.cached ? onPlay : onDownload}
            title={item.cached ? t('offActPlay') : t('offActDownload')}
            aria-label={item.cached ? t('offActPlay') : t('offActDownload')}
            className={item.cached ? 'off-act off-act--play' : 'off-act'}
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
          </button>
          <button
            type="button"
            onClick={onSave}
            disabled={saving || item.stub}
            title={t('offActSave')}
            aria-label={t('offActSave')}
            className="off-act"
          >
            <DownloadIcon size={13} />
          </button>
          {item.cached && (
            <button
              type="button"
              onClick={onRefetch}
              title={t('offActRefetch')}
              aria-label={t('offActRefetch')}
              className="off-act"
            >
              <RefreshIcon size={13} />
            </button>
          )}
          {item.cached && (
            <button
              type="button"
              onClick={onRemove}
              title={t('offRemoveCached')}
              aria-label={t('offRemoveCached')}
              className="off-act off-act--bad"
            >
              <TrashIcon size={13} />
            </button>
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
