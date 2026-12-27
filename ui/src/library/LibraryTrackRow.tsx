import { type DragEvent, type MouseEvent, memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryOrderSection, LibraryPlaySource, LibraryTrackItem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu/openMenu';
import { navigate } from '../router';
import { type SelectionKey, useRowSelect } from '../selection';
import {
  DiscIcon,
  formatCount,
  formatTime,
  GripIcon,
  HeadphonesIcon,
  HeartIcon,
  imageProxyUrl,
  ListPlusIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  PlaylistAddIcon,
  SafeImg,
  TrackRating,
} from '../ui';
import { RowLikeLeaf } from './RowLikeLeaf';
import './LibraryTrackRow.css';

export const LibraryTrackRow = memo(function LibraryTrackRow({
  item,
  index,
  source,
  selectionKey,
  orderSection,
  orderable = false,
  fixedLiked,
  fixedSuperliked,
  onDragStartUrn,
  onDropAfterUrn,
}: {
  item: LibraryTrackItem;
  index: number;
  source: LibraryPlaySource;
  selectionKey?: SelectionKey | null;
  orderSection?: LibraryOrderSection;
  orderable?: boolean;
  fixedLiked?: boolean;
  fixedSuperliked?: boolean;
  onDragStartUrn?: (urn: string) => void;
  onDropAfterUrn?: (targetUrn: string) => void;
}) {
  const t = useT();
  const playState = useSlice('player.now', (n) => (n?.track !== item.urn ? 0 : n.playing ? 2 : 1));
  const select = useRowSelect(selectionKey, item.urn);
  const active = playState > 0;
  const playing = playState === 2;
  const cover = imageProxyUrl(item.cover_raw, 't200x200');

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', { source, urn: item.urn }).catch(() => {});
  }, [source, item.urn]);

  const onMouseEnter = useCallback(() => {
    void rpc('ui.hover_track', { urn: item.urn, preview: false, hard: false }).catch(() => {});
  }, [item.urn]);

  const onMouseLeave = useCallback(() => {
    void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
  }, []);

  const onPlayNext = useCallback(
    (e?: MouseEvent) => {
      e?.stopPropagation();
      void rpc('ui.library_queue_next', { urn: item.urn }).catch(() => {});
    },
    [item.urn],
  );

  const onAddPlaylist = useCallback(
    (e?: MouseEvent) => {
      e?.stopPropagation();
      void rpc('ui.open_playlist_picker', { urn: item.urn }).catch(() => {});
    },
    [item.urn],
  );

  const onOpenAlbum = useCallback(
    (e?: MouseEvent) => {
      e?.stopPropagation();
      if (item.album_id) navigate(`/album/${encodeURIComponent(item.album_id)}`);
    },
    [item.album_id],
  );

  const onContextMenu = useCallback(
    (e: MouseEvent) => {
      openTrackMenu(e, {
        urn: item.urn,
        surface: 'library',
        selectionKey,
        orderSection: orderable ? orderSection : undefined,
      });
    },
    [item.urn, orderSection, orderable, selectionKey],
  );

  const onDragStart = useCallback(
    (e: DragEvent) => {
      if (!orderable || !onDragStartUrn) return;
      e.dataTransfer.effectAllowed = 'move';
      e.dataTransfer.setData('text/plain', item.urn);
      onDragStartUrn(item.urn);
    },
    [item.urn, onDragStartUrn, orderable],
  );

  const onDragOver = useCallback(
    (e: DragEvent) => {
      if (!orderable) return;
      e.preventDefault();
      e.dataTransfer.dropEffect = 'move';
    },
    [orderable],
  );

  const onDrop = useCallback(
    (e: DragEvent) => {
      if (!orderable || !onDropAfterUrn) return;
      e.preventDefault();
      onDropAfterUrn(item.urn);
    },
    [item.urn, onDropAfterUrn, orderable],
  );

  const rowCls = ['lib-trow', active && 'is-active', playing && 'is-playing']
    .filter(Boolean)
    .join(' ');

  return (
    <ProfileScope id="library-track-row">
      <div
        data-ui="track-row"
        data-active={active ? 'true' : undefined}
        data-picked={select['data-picked']}
        data-menu-scope={
          orderable && orderSection
            ? orderSection === 'likes'
              ? 'liked-order'
              : 'superliked-order'
            : undefined
        }
        draggable={orderable}
        data-drag-ignore-controls=""
        onClickCapture={select.onClickCapture}
        onDragStart={onDragStart}
        onDragOver={onDragOver}
        onDrop={onDrop}
        onMouseEnter={onMouseEnter}
        onMouseLeave={onMouseLeave}
        onContextMenu={onContextMenu}
        className={rowCls}
      >
        <span
          className={orderable ? 'lib-trow__grip is-live' : 'lib-trow__grip'}
          aria-hidden="true"
        >
          {orderable && <GripIcon size={13} />}
        </span>

        <button
          type="button"
          onClick={onPlay}
          aria-label={playing ? t('pause') : t('play')}
          className="lib-trow__idx"
        >
          <span className="lib-trow__num">{index + 1}</span>
          <span className="lib-trow__play">
            {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
          </span>
        </button>

        <button
          type="button"
          onClick={onPlay}
          data-ui="artwork"
          aria-label={item.title}
          className="lib-trow__art"
        >
          <SafeImg
            src={cover}
            alt=""
            loading="lazy"
            decoding="async"
            draggable={false}
            className="lib-trow__img"
            fallback={
              <span className="lib-trow__fallback" aria-hidden="true">
                <MusicNoteIcon size={14} />
              </span>
            }
          />
        </button>

        <div className="lib-trow__info">
          <button
            type="button"
            data-ui="track-title"
            onClick={(e) => {
              e.stopPropagation();
              navigate(`/track/${encodeURIComponent(item.urn)}`);
            }}
            className="lib-trow__title"
          >
            {item.title}
          </button>
          <button
            type="button"
            data-ui="artist-name"
            onClick={(e) => {
              e.stopPropagation();
              const route =
                item.artist_route ??
                (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);
              if (route) navigate(route);
            }}
            className="lib-trow__artist"
          >
            {item.artist}
          </button>
        </div>

        <TrackRating rating={item.rating} hasVideo={item.has_video} />

        <span className="lib-trow__stat lib-trow__stat--plays">
          {item.plays != null && (
            <>
              <HeadphonesIcon size={11} />
              <span>{formatCount(item.plays)}</span>
            </>
          )}
        </span>

        <span className="lib-trow__stat lib-trow__stat--likes">
          {item.likes != null && (
            <>
              <HeartIcon size={11} />
              <span>{formatCount(item.likes)}</span>
            </>
          )}
        </span>

        <div className="lib-trow__acts">
          <RowLikeLeaf urn={item.urn} fixedLiked={fixedLiked} fixedSuperliked={fixedSuperliked} />
          <button
            type="button"
            onClick={onAddPlaylist}
            title={t('addToPlaylist')}
            aria-label={t('addToPlaylist')}
            className="lib-trow__act"
          >
            <PlaylistAddIcon size={14} />
          </button>
          {item.album_id && (
            <button
              type="button"
              onClick={onOpenAlbum}
              title={t('libOpenAlbum')}
              aria-label={t('libOpenAlbum')}
              className="lib-trow__act"
            >
              <DiscIcon size={14} />
            </button>
          )}
          <button
            type="button"
            onClick={onPlayNext}
            title={t('libPlayNext')}
            aria-label={t('libPlayNext')}
            className="lib-trow__act"
          >
            <ListPlusIcon size={14} />
          </button>
        </div>

        <span className="lib-trow__dur">{formatTime(item.duration_ms / 1000)}</span>
      </div>
    </ProfileScope>
  );
});
