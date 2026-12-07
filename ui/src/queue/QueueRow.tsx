import { type MouseEvent, memo, type PointerEvent, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { QueueGroup, QueueRowTone } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import { openTrackMenu } from '../menu';
import {
  CloseIcon,
  formatTime,
  GripIcon,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  TrackRating,
} from '../ui';

export type QueueDragMeta = {
  key: string;
  urn: string;
  index: number;
  group: QueueGroup;
  title: string;
  artist: string;
  coverRaw: string | null;
};

const QueueRowNowState = memo(function QueueRowNowState({ active }: { active: boolean }) {
  const playing = useSlice('player.now', (n) => Boolean(active && n?.playing));
  if (!active) return null;
  return (
    <>
      <span data-scheme="dark" className="q-row__eq">
        <span className="q-bars" data-live={playing ? 'true' : undefined}>
          <i />
          <i />
          <i />
        </span>
      </span>
      <span data-scheme="dark" className="q-row__ov">
        {playing ? <PauseIcon size={12} /> : <PlayIcon size={12} />}
      </span>
    </>
  );
});

export const QueueRow = memo(function QueueRow({
  itemKey,
  urn,
  title,
  artist,
  coverRaw,
  durationMs,
  hasVideo,
  local,
  index,
  at,
  tone,
  group,
  sortable,
  dragging,
  onGripDown,
}: {
  itemKey: string;
  urn: string;
  title: string;
  artist: string;
  coverRaw: string | null;
  durationMs: number;
  hasVideo: boolean;
  local: boolean;
  index: number;
  at: number;
  tone: QueueRowTone;
  group: QueueGroup;
  sortable: boolean;
  dragging: boolean;
  onGripDown: (event: PointerEvent<HTMLSpanElement>, meta: QueueDragMeta) => void;
}) {
  const t = useT();
  const rating = useSlice(`rating:${urn}`, (v) => v ?? null);
  const cover = imageProxyUrl(coverRaw, 't200x200');
  const isNow = tone === 'now';

  const onPlay = useCallback(() => {
    if (isNow) {
      void rpc('player.toggle').catch(() => {});
    } else {
      void rpc('player.play_index', { index }).catch(() => {});
    }
  }, [index, isNow]);

  const onRemove = useCallback(
    (event: MouseEvent) => {
      event.stopPropagation();
      void rpc('player.queue_remove', { index }).catch(() => {});
    },
    [index],
  );

  const onContextMenu = useCallback(
    (event: MouseEvent) => {
      openTrackMenu(event, { urn, surface: 'queue', queueIndex: index });
    },
    [index, urn],
  );

  const onPointerDown = useCallback(
    (event: PointerEvent<HTMLSpanElement>) => {
      if (!sortable) return;
      onGripDown(event, { key: itemKey, urn, index, group, title, artist, coverRaw });
    },
    [artist, coverRaw, group, index, itemKey, onGripDown, sortable, title, urn],
  );

  return (
    <ProfileScope id="queue-row">
      <div
        data-ui="queue-item"
        data-tone={tone}
        data-q-at={at}
        data-q-index={index}
        data-dragging={dragging ? 'true' : undefined}
        tabIndex={0}
        aria-current={isNow || undefined}
        onClick={onPlay}
        onContextMenu={onContextMenu}
        className={dragging ? 'q-row is-dragging' : 'q-row'}
      >
        <span
          data-ui={sortable ? 'queue-grip' : undefined}
          aria-label={sortable ? t('qReorderGrip') : undefined}
          onClick={(e) => e.stopPropagation()}
          onPointerDown={sortable ? onPointerDown : undefined}
          className={sortable ? 'q-row__grip is-live' : 'q-row__grip'}
        >
          {sortable && <GripIcon size={14} />}
        </span>

        <span className="q-row__art" data-ui="artwork">
          {cover ? (
            <img src={cover} alt="" loading="lazy" decoding="async" draggable={false} />
          ) : (
            <span className="q-row__fb" aria-hidden="true">
              <MusicNoteIcon size={14} />
            </span>
          )}
          {isNow ? (
            <QueueRowNowState active />
          ) : (
            <span data-scheme="dark" className="q-row__ov">
              <PlayIcon size={12} />
            </span>
          )}
        </span>

        <span className="q-row__copy">
          <span data-ui="track-title" className={isNow ? 'q-row__title is-now' : 'q-row__title'}>
            {title}
          </span>
          {artist && (
            <span data-ui="artist-name" className="q-row__artist">
              {artist}
            </span>
          )}
        </span>

        <TrackRating rating={rating} hasVideo={hasVideo} />

        <span className="q-row__tail">
          <span className="q-row__dur">{durationMs > 0 ? formatTime(durationMs / 1000) : ''}</span>
          <span className="q-row__acts" onClick={(e) => e.stopPropagation()}>
            {!local && <RowLikeLeaf urn={urn} />}
            {!isNow && (
              <button
                type="button"
                data-ui="queue-remove"
                aria-label={t('qRemove')}
                title={t('qRemove')}
                onClick={onRemove}
                className="q-row__rm"
              >
                <CloseIcon size={13} />
              </button>
            )}
          </span>
        </span>
      </div>
    </ProfileScope>
  );
});

export const QueueRowLifted = memo(function QueueRowLifted({
  title,
  artist,
  coverRaw,
}: {
  title: string;
  artist: string;
  coverRaw: string | null;
}) {
  const cover = imageProxyUrl(coverRaw, 't200x200');

  return (
    <div className="q-lifted">
      <span className="q-lifted__grip">
        <GripIcon size={14} />
      </span>
      <span className="q-row__art">
        {cover ? (
          <img src={cover} alt="" decoding="async" />
        ) : (
          <span className="q-row__fb" aria-hidden="true">
            <MusicNoteIcon size={14} />
          </span>
        )}
      </span>
      <span className="q-row__copy">
        <span className="q-row__title">{title}</span>
        {artist && <span className="q-row__artist">{artist}</span>}
      </span>
    </div>
  );
});
