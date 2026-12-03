import { type MouseEvent, memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { SearchTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  DiscIcon,
  formatCount,
  formatTime,
  HeadphonesIcon,
  HeartIcon,
  imageProxyUrl,
  ListPlusIcon,
  Menu,
  MenuItem,
  MenuSeparator,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  PlaylistAddIcon,
  TrackRating,
} from '../ui';
import './SearchTrackRow.css';

const SearchLikeLeaf = memo(function SearchLikeLeaf({ urn }: { urn: string }) {
  const t = useT();
  const liked = useSlice(`reaction:${urn}`, (r) => r?.liked ?? false);
  const superliked = useSlice(`reaction:${urn}`, (r) => r?.superliked ?? false);

  const onClick = useCallback(
    (e: MouseEvent) => {
      e.stopPropagation();
      void rpc('library.like', { urn, on: !liked }).catch(() => {});
    },
    [liked, urn],
  );

  return (
    <button
      type="button"
      data-ui="like-button"
      onClick={onClick}
      aria-label={liked ? t('unlike') : t('like')}
      title={liked ? t('unlike') : t('like')}
      className={
        superliked
          ? 'sr-trow__act sr-trow__like is-super'
          : liked
            ? 'sr-trow__act sr-trow__like is-liked'
            : 'sr-trow__act sr-trow__like'
      }
    >
      <HeartIcon size={14} filled={liked || superliked} />
    </button>
  );
});

export const SearchTrackRow = memo(function SearchTrackRow({
  item,
  index,
}: {
  item: SearchTrackItem;
  index: number;
}) {
  const t = useT();
  const playState = useSlice('player.now', (n) => (n?.track !== item.urn ? 0 : n.playing ? 2 : 1));
  const active = playState > 0;
  const playing = playState === 2;
  const [menuAt, setMenuAt] = useState<{ x: number; y: number } | null>(null);
  const cover = imageProxyUrl(item.coverRaw, 't200x200');

  const onPlay = useCallback(() => {
    if (item.locked) return;
    void rpc('ui.search_play_track', { source: 'tracks', urn: item.urn }).catch(() => {});
  }, [item.locked, item.urn]);

  const onEnter = useCallback(() => {
    if (!item.locked) void rpc('ui.search_hover', { urn: item.urn }).catch(() => {});
  }, [item.locked, item.urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.search_hover', { urn: null }).catch(() => {});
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

  const onContextMenu = useCallback((e: MouseEvent) => {
    e.preventDefault();
    void rpc('ui.search_hover', { urn: null }).catch(() => {});
    setMenuAt({ x: e.clientX, y: e.clientY });
  }, []);

  const rowCls = [
    'sr-trow',
    active && 'is-active',
    playing && 'is-playing',
    item.locked && 'is-locked',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <>
      <div
        data-ui="track-row"
        data-active={active ? 'true' : undefined}
        className={rowCls}
        onMouseEnter={onEnter}
        onMouseLeave={onLeave}
        onContextMenu={onContextMenu}
      >
        <button
          type="button"
          className="sr-trow__idx"
          aria-label={playing ? t('pause') : t('play')}
          onClick={onPlay}
        >
          <span className="sr-trow__num">{index + 1}</span>
          <span className="sr-trow__play">
            {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
          </span>
        </button>

        <button
          type="button"
          data-ui="artwork"
          className="sr-trow__art"
          aria-label={item.title}
          onClick={onPlay}
        >
          {cover ? (
            <img
              src={cover}
              alt=""
              loading="lazy"
              decoding="async"
              draggable={false}
              className="sr-trow__img"
            />
          ) : (
            <span className="sr-trow__fb" aria-hidden="true">
              <MusicNoteIcon size={14} />
            </span>
          )}
        </button>

        <div className="sr-trow__info">
          <button
            type="button"
            data-ui="track-title"
            className="sr-trow__title"
            onClick={() => navigate(`/track/${encodeURIComponent(item.urn)}`)}
          >
            {item.title}
          </button>
          <button
            type="button"
            data-ui="artist-name"
            className="sr-trow__artist"
            onClick={() =>
              item.artistUrn && navigate(`/user/${encodeURIComponent(item.artistUrn)}`)
            }
          >
            {item.artist}
          </button>
        </div>

        <TrackRating rating={item.rating} hasVideo={item.hasVideo} />

        <span className="sr-trow__stat sr-trow__stat--plays">
          {item.plays != null && (
            <>
              <HeadphonesIcon size={11} />
              <span>{formatCount(item.plays)}</span>
            </>
          )}
        </span>

        <span className="sr-trow__stat sr-trow__stat--likes">
          {item.likes != null && (
            <>
              <HeartIcon size={11} />
              <span>{formatCount(item.likes)}</span>
            </>
          )}
        </span>

        <div className="sr-trow__acts">
          <SearchLikeLeaf urn={item.urn} />
          <button
            type="button"
            className="sr-trow__act"
            title={t('addToPlaylist')}
            aria-label={t('addToPlaylist')}
            onClick={onAddPlaylist}
          >
            <PlaylistAddIcon size={14} />
          </button>
          {item.albumId && (
            <button
              type="button"
              className="sr-trow__act"
              title={t('libOpenAlbum')}
              aria-label={t('libOpenAlbum')}
              onClick={() => item.albumId && navigate(`/album/${encodeURIComponent(item.albumId)}`)}
            >
              <DiscIcon size={14} />
            </button>
          )}
          <button
            type="button"
            className="sr-trow__act"
            title={t('libPlayNext')}
            aria-label={t('libPlayNext')}
            onClick={onPlayNext}
          >
            <ListPlusIcon size={14} />
          </button>
        </div>

        <span className="sr-trow__dur">{formatTime(item.durationMs / 1000)}</span>
      </div>

      {menuAt && (
        <Menu open point={menuAt} onClose={() => setMenuAt(null)}>
          <MenuItem
            icon={<ListPlusIcon size={14} />}
            label={t('libPlayNext')}
            onClick={() => {
              onPlayNext();
              setMenuAt(null);
            }}
          />
          <MenuItem
            icon={<PlaylistAddIcon size={14} />}
            label={t('addToPlaylist')}
            onClick={() => {
              onAddPlaylist();
              setMenuAt(null);
            }}
          />
          <MenuSeparator />
          <MenuItem
            label={t('navTrack')}
            onClick={() => {
              navigate(`/track/${encodeURIComponent(item.urn)}`);
              setMenuAt(null);
            }}
          />
          {item.artistUrn && (
            <MenuItem
              label={t('navArtist')}
              onClick={() => {
                if (item.artistUrn) navigate(`/user/${encodeURIComponent(item.artistUrn)}`);
                setMenuAt(null);
              }}
            />
          )}
        </Menu>
      )}
    </>
  );
});
