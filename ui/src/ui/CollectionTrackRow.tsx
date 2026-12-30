import { type MouseEvent, memo, type PointerEvent as ReactPointerEvent, useCallback } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useLang, useT } from '../i18n';
import { openTrackMenu, RowMenuButton } from '../menu';
import { navigate } from '../router';
import { useRowSelect } from '../selection';
import {
  CollectionTrackActions,
  type CollectionTrackRowProps,
  sameCollectionTrack,
} from './CollectionTrackParts';
import { formatCount, formatDateShort, formatTime } from './clock';
import { DownloadedMark } from './DownloadedMark';
import {
  GripIcon,
  HeadphonesIcon,
  HeartIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  TrashIcon,
} from './Icons';
import { imageProxyUrl } from './media';
import { PreviewRing } from './PreviewRing';
import { SafeImg } from './SafeImg';
import { TrackRating } from './TrackRating';
import './CollectionTrackRow.css';

export type { CollectionTrackRowProps };

function sameRowProps(a: CollectionTrackRowProps, b: CollectionTrackRowProps): boolean {
  return (
    a.index === b.index &&
    a.selectionKey === b.selectionKey &&
    a.playlistUrn === b.playlistUrn &&
    a.menuSurface === b.menuSurface &&
    a.reorderable === b.reorderable &&
    a.reserveGrip === b.reserveGrip &&
    a.dragging === b.dragging &&
    a.showGenreBar === b.showGenreBar &&
    a.showAddToPlaylist === b.showAddToPlaylist &&
    a.showReleaseDate === b.showReleaseDate &&
    a.orderSection === b.orderSection &&
    a.fixedLiked === b.fixedLiked &&
    a.fixedSuperliked === b.fixedSuperliked &&
    a.onPlay === b.onPlay &&
    a.onHover === b.onHover &&
    a.onRemove === b.onRemove &&
    a.onPointerDownRow === b.onPointerDownRow &&
    sameCollectionTrack(a.item, b.item)
  );
}

export const CollectionTrackRow = memo(function CollectionTrackRow({
  item,
  index,
  selectionKey,
  playlistUrn,
  menuSurface = 'collection',
  reorderable = false,
  reserveGrip = false,
  dragging = false,
  showGenreBar = false,
  showAddToPlaylist = false,
  showReleaseDate = false,
  orderSection,
  fixedLiked,
  fixedSuperliked,
  onPlay,
  onHover,
  onRemove,
  onPointerDownRow,
}: CollectionTrackRowProps) {
  const t = useT();
  const lang = useLang();
  const mobile = useMobileUi();
  const playState = useSlice('player.now', (n) => (n?.track !== item.urn ? 0 : n.playing ? 2 : 1));
  const select = useRowSelect(selectionKey, item.urn);
  const active = playState > 0;
  const playing = playState === 2;
  const cover = imageProxyUrl(item.cover_raw, 't200x200');

  const handlePlay = useCallback(() => {
    onPlay(index);
  }, [index, onPlay]);

  const handlePlayNext = useCallback(
    (e?: MouseEvent) => {
      e?.stopPropagation();
      void rpc('ui.library_queue_next', { urn: item.urn }).catch(() => {});
    },
    [item.urn],
  );

  const handleAddPlaylist = useCallback(
    (e?: MouseEvent) => {
      e?.stopPropagation();
      void rpc('ui.open_playlist_picker', { urn: item.urn }).catch(() => {});
    },
    [item.urn],
  );

  const handleRemove = useCallback(
    (e?: MouseEvent) => {
      e?.stopPropagation();
      onRemove?.(item.urn);
    },
    [item.urn, onRemove],
  );

  const handleOpenAlbum = useCallback(
    (e?: MouseEvent) => {
      e?.stopPropagation();
      if (item.album_id) navigate(`/album/${encodeURIComponent(item.album_id)}`);
    },
    [item.album_id],
  );

  const handleContextMenu = useCallback(
    (e: MouseEvent) => {
      openTrackMenu(e, {
        urn: item.urn,
        surface: menuSurface,
        selectionKey,
        playlistUrn,
        orderSection: reorderable ? (orderSection ?? undefined) : undefined,
      });
    },
    [item.urn, menuSurface, orderSection, playlistUrn, reorderable, selectionKey],
  );

  const handlePointerDown = useCallback(
    (e: ReactPointerEvent<HTMLDivElement>) => {
      if (!reorderable || !onPointerDownRow) return;
      onPointerDownRow(index, e);
    },
    [index, onPointerDownRow, reorderable],
  );

  const handleEnter = useCallback(() => {
    onHover?.(item.urn);
  }, [item.urn, onHover]);

  const handleLeave = useCallback(() => {
    onHover?.(null);
  }, [onHover]);

  const releaseLabel = showReleaseDate
    ? formatDateShort(item.release_date, lang) ||
      (item.release_year ? String(item.release_year) : '')
    : '';
  const cls = ['ui-crow', active && 'is-active', playing && 'is-playing'].filter(Boolean).join(' ');

  return (
    <ProfileScope id="track-row">
      <div
        data-ui="track-row"
        data-active={active ? 'true' : undefined}
        data-picked={select['data-picked']}
        data-menu-scope={
          reorderable && orderSection
            ? orderSection === 'likes'
              ? 'liked-order'
              : 'superliked-order'
            : undefined
        }
        data-dragging={dragging ? 'true' : undefined}
        onClickCapture={select.onClickCapture}
        onPointerDown={reorderable ? handlePointerDown : undefined}
        onContextMenu={mobile ? undefined : handleContextMenu}
        onMouseEnter={onHover ? handleEnter : undefined}
        onMouseLeave={onHover ? handleLeave : undefined}
        className={cls}
      >
        {showGenreBar && item.genre_color && (
          <span
            className="ui-crow__bar"
            style={{ background: item.genre_color, opacity: active ? 1 : 0.42 }}
            aria-hidden="true"
          />
        )}

        {(reorderable || reserveGrip) && (
          <span className="ui-crow__grip" aria-hidden="true">
            {reorderable && <GripIcon size={13} />}
          </span>
        )}

        <button
          type="button"
          onClick={handlePlay}
          aria-label={playing ? t('pause') : t('play')}
          className="ui-crow__idx"
        >
          <span className="ui-crow__num">{index + 1}</span>
          <span className="ui-crow__play">
            {playing ? <PauseIcon size={12} /> : <PlayIcon size={12} />}
          </span>
        </button>

        <button
          type="button"
          onClick={handlePlay}
          data-ui="artwork"
          aria-label={item.title}
          className="ui-crow__art"
        >
          <SafeImg
            src={cover}
            alt=""
            loading="lazy"
            decoding="async"
            draggable={false}
            className="ui-crow__img"
            fallback={
              <span className="ui-crow__fallback" aria-hidden="true">
                <MusicNoteIcon size={14} />
              </span>
            }
          />
          <PreviewRing urn={item.urn} radius={9} />
        </button>

        <div className="ui-crow__info">
          <div className="ui-crow__head">
            <button
              type="button"
              data-ui="track-title"
              onClick={() => {
                if (mobile) handlePlay();
                else navigate(`/track/${encodeURIComponent(item.urn)}`);
              }}
              className="ui-crow__title"
            >
              {item.title}
            </button>
            <DownloadedMark urn={item.urn} className="ui-crow__dl" />
          </div>
          <div className="ui-crow__sub">
            <button
              type="button"
              data-ui="artist-name"
              onClick={() => {
                const route =
                  item.artist_route ??
                  (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);
                if (route) navigate(route);
              }}
              className="ui-crow__artist"
            >
              {item.artist}
            </button>
            {releaseLabel && (
              <span className="ui-crow__date">
                <span aria-hidden="true">·</span>
                <span>{releaseLabel}</span>
              </span>
            )}
          </div>
        </div>

        <span className="ui-crow__rate">
          <TrackRating rating={item.rating} hasVideo={item.has_video} />
        </span>

        <span className="ui-crow__stat ui-crow__stat--plays">
          {item.plays != null && (
            <>
              <HeadphonesIcon size={11} />
              <span>{formatCount(item.plays)}</span>
            </>
          )}
        </span>

        <span className="ui-crow__stat ui-crow__stat--likes">
          {item.likes != null && (
            <>
              <HeartIcon size={11} />
              <span>{formatCount(item.likes)}</span>
            </>
          )}
        </span>

        <CollectionTrackActions
          urn={item.urn}
          albumId={item.album_id}
          showAddToPlaylist={showAddToPlaylist}
          fixedLiked={fixedLiked}
          fixedSuperliked={fixedSuperliked}
          onAddPlaylist={handleAddPlaylist}
          onOpenAlbum={handleOpenAlbum}
          onPlayNext={handlePlayNext}
        />

        <span className="ui-crow__dur">{formatTime(item.duration_ms / 1000)}</span>

        {onRemove && (
          <button
            type="button"
            onClick={handleRemove}
            title={t('plRemoveTrack')}
            aria-label={t('plRemoveTrack')}
            className="ui-crow__rm"
          >
            <TrashIcon size={13} />
          </button>
        )}

        {mobile && (
          <RowMenuButton
            className="ui-crow__more"
            urn={item.urn}
            surface={menuSurface}
            selectionKey={selectionKey}
            playlistUrn={playlistUrn}
            orderSection={reorderable ? (orderSection ?? undefined) : undefined}
          />
        )}
      </div>
    </ProfileScope>
  );
}, sameRowProps);
