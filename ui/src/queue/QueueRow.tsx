import { type MouseEvent, memo, type PointerEvent, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { QueueGroup, QueueRowTone, TrackRating as TrackRatingData } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import {
  CloseIcon,
  DownloadedMark,
  formatTime,
  GripIcon,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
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

function readRowIndex(el: Element): number {
  const slot = el.closest<HTMLElement>('[data-q-index]');
  return slot ? Number(slot.dataset.qIndex) : -1;
}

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

type QueueRowProps = {
  itemKey: string;
  urn: string;
  title: string;
  artist: string;
  artistRoute: string | null;
  coverRaw: string | null;
  durationMs: number;
  rating: TrackRatingData | null;
  liked: boolean;
  superliked: boolean;
  hasVideo: boolean;
  local: boolean;
  tone: QueueRowTone;
  group: QueueGroup;
  sortable: boolean;
  dragging: boolean;
  onGripDown: (event: PointerEvent<HTMLSpanElement>, meta: QueueDragMeta) => void;
};

function sameQueueRowProps(a: QueueRowProps, b: QueueRowProps): boolean {
  return (
    a.itemKey === b.itemKey &&
    a.urn === b.urn &&
    a.title === b.title &&
    a.artist === b.artist &&
    a.artistRoute === b.artistRoute &&
    a.coverRaw === b.coverRaw &&
    a.durationMs === b.durationMs &&
    a.liked === b.liked &&
    a.superliked === b.superliked &&
    a.hasVideo === b.hasVideo &&
    a.local === b.local &&
    a.tone === b.tone &&
    a.group === b.group &&
    a.sortable === b.sortable &&
    a.dragging === b.dragging &&
    a.onGripDown === b.onGripDown &&
    a.rating?.tier === b.rating?.tier &&
    a.rating?.quality === b.rating?.quality
  );
}

export const QueueRow = memo(function QueueRow({
  itemKey,
  urn,
  title,
  artist,
  artistRoute,
  coverRaw,
  durationMs,
  rating,
  liked,
  superliked,
  hasVideo,
  local,
  tone,
  group,
  sortable,
  dragging,
  onGripDown,
}: QueueRowProps) {
  const t = useT();
  const cover = imageProxyUrl(coverRaw, 't200x200');
  const isNow = tone === 'now';

  const onPlay = useCallback(
    (event: MouseEvent<HTMLDivElement>) => {
      if (isNow) {
        void rpc('player.toggle').catch(() => {});
        return;
      }
      const index = readRowIndex(event.currentTarget);
      if (index >= 0) void rpc('player.play_index', { index }).catch(() => {});
    },
    [isNow],
  );

  const onRemove = useCallback((event: MouseEvent<HTMLButtonElement>) => {
    event.stopPropagation();
    const index = readRowIndex(event.currentTarget);
    if (index >= 0) void rpc('player.queue_remove', { index }).catch(() => {});
  }, []);

  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLDivElement>) => {
      const index = readRowIndex(event.currentTarget);
      openTrackMenu(event, { urn, surface: 'queue', queueIndex: index >= 0 ? index : undefined });
    },
    [urn],
  );

  const onPointerDown = useCallback(
    (event: PointerEvent<HTMLSpanElement>) => {
      if (!sortable) return;
      const index = readRowIndex(event.currentTarget);
      if (index < 0) return;
      onGripDown(event, { key: itemKey, urn, index, group, title, artist, coverRaw });
    },
    [artist, coverRaw, group, itemKey, onGripDown, sortable, title, urn],
  );

  return (
    <ProfileScope id="queue-row">
      <div
        data-ui="queue-item"
        data-tone={tone}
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
          <SafeImg
            src={cover}
            alt=""
            loading="lazy"
            decoding="async"
            draggable={false}
            fallback={
              <span className="q-row__fb" aria-hidden="true">
                <MusicNoteIcon size={14} />
              </span>
            }
          />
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
          {artist &&
            (artistRoute ? (
              <button
                type="button"
                data-ui="artist-name"
                onClick={(e) => {
                  e.stopPropagation();
                  navigate(artistRoute);
                }}
                className="q-row__artist q-row__artist--link"
              >
                {artist}
              </button>
            ) : (
              <span data-ui="artist-name" className="q-row__artist">
                {artist}
              </span>
            ))}
        </span>

        <DownloadedMark urn={urn} className="q-row__dl" />
        <TrackRating rating={rating} hasVideo={hasVideo} />

        <span className="q-row__tail">
          <span className="q-row__dur">{durationMs > 0 ? formatTime(durationMs / 1000) : ''}</span>
          <span className="q-row__acts" onClick={(e) => e.stopPropagation()}>
            {!local && (
              <RowLikeLeaf urn={urn} initialLiked={liked} initialSuperliked={superliked} />
            )}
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
}, sameQueueRowProps);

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
        <SafeImg
          src={cover}
          alt=""
          decoding="async"
          fallback={
            <span className="q-row__fb" aria-hidden="true">
              <MusicNoteIcon size={14} />
            </span>
          }
        />
      </span>
      <span className="q-row__copy">
        <span className="q-row__title">{title}</span>
        {artist && <span className="q-row__artist">{artist}</span>}
      </span>
    </div>
  );
});
