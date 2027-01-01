import { type MouseEvent, memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type {
  LibraryLocalItem,
  LibraryPlaylistItem,
  LibraryPlaySource,
  LibraryTrackItem,
  LibraryUserItem,
  PlaylistKind,
} from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openAlbumMenu, openArtistMenu, openPlaylistMenu, openTrackMenu } from '../menu';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import {
  Card,
  DiscIcon,
  formatCount,
  HardDriveIcon,
  imageProxyUrl,
  ListMusicIcon,
  LockIcon,
  PlayIcon,
  SafeImg,
  TrackRating,
  UserIcon,
  UsersIcon,
} from '../ui';
import { RowLikeLeaf } from './RowLikeLeaf';
import './LibraryCards.css';

export { RowLikeLeaf };

const KIND_LABELS: Record<PlaylistKind, MessageKey> = {
  playlist: 'libKindSet',
  album: 'libKindAlbum',
  ep: 'libKindEp',
  single: 'libKindSingle',
  compilation: 'libKindCompilation',
  unknown: 'libKindSet',
};

export const LibraryTrackCard = memo(function LibraryTrackCard({
  item,
  source,
  fixedLiked,
  fixedSuperliked,
}: {
  item: LibraryTrackItem;
  source: LibraryPlaySource;
  fixedLiked?: boolean;
  fixedSuperliked?: boolean;
}) {
  const active = useSlice('player.now', (n) => n?.track === item.urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.urn));
  const cover = imageProxyUrl(item.cover_raw, 't300x300');

  const artistRoute =
    item.artist_route ?? (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);

  const onOpen = useCallback(() => {
    void rpc('ui.library_play_track', { source, urn: item.urn }).catch(() => {});
  }, [source, item.urn]);

  const onTitleClick = useCallback(() => {
    navigate(`/track/${encodeURIComponent(item.urn)}`);
  }, [item.urn]);

  const onSubtitleClick = useCallback(() => {
    if (artistRoute) navigate(artistRoute);
  }, [artistRoute]);

  return (
    <Card
      size="md"
      width={150}
      dataUi="track-card"
      scrollKey={item.urn}
      cover={cover}
      title={item.title}
      subtitle={item.artist}
      active={active}
      playing={playing}
      onOpen={onOpen}
      onTitleClick={onTitleClick}
      onSubtitleClick={artistRoute ? onSubtitleClick : undefined}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'library' })}
      bottomLeft={<TrackRating rating={item.rating} hasVideo={item.has_video} onArt />}
      downloadedUrn={item.urn}
      action={
        <RowLikeLeaf urn={item.urn} fixedLiked={fixedLiked} fixedSuperliked={fixedSuperliked} />
      }
    />
  );
});

export const LibraryPlaylistCard = memo(function LibraryPlaylistCard({
  item,
  rail = false,
}: {
  item: LibraryPlaylistItem;
  rail?: boolean;
}) {
  const t = useT();
  const cover = imageProxyUrl(item.cover_raw, 't300x300');
  const active = useSlice(
    'player.queue',
    (q) => q?.context?.kind === 'playlist' && q.context.id === item.urn,
  );
  const playing = useSlice('player.now', (n) => Boolean(active && n?.playing));

  const openPlaylist = useCallback(() => {
    if (item.album_id) {
      navigate(`/album/${encodeURIComponent(item.album_id)}`);
    } else {
      navigate(`/playlist/${encodeURIComponent(item.urn)}`);
    }
  }, [item.album_id, item.urn]);

  const playPlaylist = useCallback(
    (e: MouseEvent) => {
      e.stopPropagation();
      if (item.album_id) {
        void rpc('library.play_album', { id: item.album_id }).catch(() => {});
      } else {
        void rpc('ui.library_play_playlist', { urn: item.urn }).catch(() => {});
      }
    },
    [item.album_id, item.urn],
  );

  const kindLabel = item.release_kind ? t(KIND_LABELS[item.release_kind]) : null;
  const owner = item.owner || t('libUnknownArtist');

  return (
    <Card
      size="md"
      width={rail ? 150 : undefined}
      dataUi="playlist-card"
      scrollKey={item.urn}
      cover={cover}
      title={item.title}
      subtitle={owner}
      active={active}
      playing={playing}
      showPlayOverlay={false}
      onOpen={openPlaylist}
      onTitleClick={openPlaylist}
      onContextMenu={(e) =>
        item.album_id
          ? openAlbumMenu(e, {
              id: item.album_id,
              title: item.title,
              artist: item.owner,
              coverRaw: item.cover_raw,
              scPlaylistUrn: item.urn.startsWith('soundcloud:') ? item.urn : null,
            })
          : openPlaylistMenu(e, item.urn)
      }
      topLeft={
        item.sharing === 'private' ? (
          <span
            data-scheme="dark"
            title={t('libPrivate')}
            aria-label={t('libPrivate')}
            className="lib-pl-badge lib-pl-badge--priv"
          >
            <LockIcon size={11} />
          </span>
        ) : undefined
      }
      topRight={
        kindLabel ? (
          <span data-scheme="dark" className="lib-pl-badge">
            <DiscIcon size={11} />
            {kindLabel}
          </span>
        ) : undefined
      }
      bottomRight={
        item.track_count != null ? (
          <span data-scheme="dark" className="lib-pl-badge">
            <ListMusicIcon size={11} />
            {item.track_count}
          </span>
        ) : undefined
      }
      action={
        <button
          type="button"
          data-scheme="dark"
          aria-label={t('play')}
          title={t('play')}
          onClick={playPlaylist}
          className="lib-pl-play"
        >
          <PlayIcon size={14} />
        </button>
      }
    />
  );
});

export const LibraryArtistCard = memo(function LibraryArtistCard({
  item,
  rail = false,
}: {
  item: LibraryUserItem;
  rail?: boolean;
}) {
  const t = useT();
  const cover = imageProxyUrl(item.avatar_raw, 't300x300');
  const subtitle =
    item.followers != null ? t('homeFollowers', { value: formatCount(item.followers) }) : undefined;

  const openUser = useCallback(() => {
    navigate(`/user/${encodeURIComponent(item.urn)}`);
  }, [item.urn]);

  if (rail) {
    return (
      <Card
        size="md"
        width={150}
        dataUi="shelf-card"
        scrollKey={item.urn}
        cover={cover}
        title={item.username}
        subtitle={subtitle}
        showPlayOverlay={false}
        onOpen={openUser}
        onContextMenu={(e) =>
          openArtistMenu(e, {
            id: item.urn,
            kind: 'user',
            name: item.username,
            avatarRaw: item.avatar_raw,
          })
        }
      />
    );
  }

  return (
    <button
      type="button"
      data-ui="shelf-card"
      onClick={openUser}
      onContextMenu={(e) =>
        openArtistMenu(e, {
          id: item.urn,
          kind: 'user',
          name: item.username,
          avatarRaw: item.avatar_raw,
        })
      }
      className="lib-user-panel"
    >
      <div className="lib-user-panel__avatar">
        <SafeImg
          src={cover}
          alt={item.username}
          loading="lazy"
          decoding="async"
          draggable={false}
          className="lib-user-panel__img"
          fallback={
            <span className="lib-user-panel__fb" aria-hidden="true">
              <UserIcon size={32} />
            </span>
          }
        />
      </div>
      <div className="lib-user-panel__meta">
        <p className="lib-user-panel__name">
          <StyledNick userId={item.urn} name={item.username} compact />
        </p>
        {item.followers != null && (
          <div className="lib-user-panel__stats">
            <UsersIcon size={10} />
            <span>{formatCount(item.followers)}</span>
          </div>
        )}
      </div>
    </button>
  );
});

export const LibraryLocalCard = memo(function LibraryLocalCard({
  item,
}: {
  item: LibraryLocalItem;
}) {
  const active = useSlice('player.now', (n) => n?.track === item.urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.urn));
  const cover = imageProxyUrl(item.cover_raw, 't300x300');

  const onOpen = useCallback(() => {
    void rpc('ui.library_play_track', { source: 'hub_local', urn: item.urn }).catch(() => {});
  }, [item.urn]);

  return (
    <Card
      size="md"
      width={150}
      dataUi="track-card"
      scrollKey={item.urn}
      cover={cover}
      title={item.title}
      subtitle={item.artist}
      active={active}
      playing={playing}
      onOpen={onOpen}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'offline' })}
      topLeft={
        <span data-scheme="dark" className="lib-pl-badge">
          <HardDriveIcon size={11} />
        </span>
      }
    />
  );
});
