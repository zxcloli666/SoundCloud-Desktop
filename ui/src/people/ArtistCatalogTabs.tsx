import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ArtistAlbumCardItem, ArtistRelatedItem } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openAlbumMenu, openArtistMenu } from '../menu';
import { navigate } from '../router';
import {
  Avatar,
  DiscIcon,
  Empty,
  GlobeIcon,
  imageProxyUrl,
  RefreshIcon,
  SafeImg,
  Skeleton,
  UsersIcon,
} from '../ui';

function albumKindKey(kind: string): MessageKey {
  switch (kind) {
    case 'ep':
      return 'artKindEp';
    case 'single':
      return 'artKindSingle';
    case 'compilation':
      return 'artKindCompilation';
    default:
      return 'artKindAlbum';
  }
}

const AlbumTile = memo(function AlbumTile({ album }: { album: ArtistAlbumCardItem }) {
  const t = useT();
  const cover = imageProxyUrl(album.cover_raw, 't500x500');
  const kindLabel = t(albumKindKey(album.kind));
  const targetRoute = album.route || `/album/${encodeURIComponent(album.id)}`;
  const tracksCount = album.total_track_count ?? album.available_track_count;

  return (
    <button
      type="button"
      onClick={() => navigate(targetRoute)}
      onContextMenu={(e) =>
        openAlbumMenu(e, {
          id: album.album_id ?? album.id,
          title: album.title,
          coverRaw: album.cover_raw,
          scPlaylistUrn: album.sc_playlist_urn,
        })
      }
      className="art-album-card"
    >
      <div className="art-album-card__art">
        <SafeImg
          src={cover}
          alt={album.title}
          loading="lazy"
          decoding="async"
          draggable={false}
          fallback={<DiscIcon size={34} />}
        />
        <span data-scheme="dark" className="art-album-card__kind">
          {kindLabel}
        </span>
      </div>
      <div>
        <p className="art-album-card__title">{album.title}</p>
        <p className="art-album-card__sub">
          {album.role === 'primary' ? kindLabel : t('artFeatured')}
          {album.release_year != null ? ` · ${album.release_year}` : ''}
          {tracksCount != null && tracksCount > 0 ? ` · ${tracksCount}` : ''}
        </p>
      </div>
    </button>
  );
});

export const ArtistAlbumsPanel = memo(function ArtistAlbumsPanel() {
  const t = useT();
  const albums = useSlice('ui.artist_albums', (v) => v);
  if (!albums) return null;
  if (albums.loading) {
    return (
      <div className="art-albums-grid">
        <Skeleton height={220} radius={16} />
        <Skeleton height={220} radius={16} />
        <Skeleton height={220} radius={16} />
        <Skeleton height={220} radius={16} />
      </div>
    );
  }
  if (albums.error && albums.total === 0) {
    return (
      <Empty
        icon={<DiscIcon size={22} />}
        title={t('libSyncFailed')}
        hint={albums.error}
        actionLabel={t('retry')}
        actionIcon={<RefreshIcon size={14} />}
        onAction={() => void rpc('ui.artist_retry', { scope: 'albums' }).catch(() => {})}
      />
    );
  }
  if (albums.total === 0) {
    return <Empty icon={<DiscIcon size={22} />} title={t('artNoAlbums')} />;
  }
  return (
    <div className="art-timeline">
      {albums.buckets.map((bucket) => (
        <div key={bucket.year ?? 'undated'} className="art-year-row">
          <div className="art-year-mark">
            <span className="art-year-mark__num">{bucket.year ?? '∞'}</span>
            <span className="art-year-mark__sub">
              {bucket.year != null ? t('artReleaseYear') : t('artUnknownYear')} ·{' '}
              {bucket.items.length}
            </span>
          </div>
          <div className="art-albums-grid">
            {bucket.items.map((album) => (
              <AlbumTile key={`${album.id}-${album.title}`} album={album} />
            ))}
          </div>
        </div>
      ))}
    </div>
  );
});

const RelatedArtistTile = memo(function RelatedArtistTile({ item }: { item: ArtistRelatedItem }) {
  const t = useT();
  return (
    <button
      type="button"
      onClick={() => navigate(`/artist/${encodeURIComponent(item.id)}`)}
      onContextMenu={(e) =>
        openArtistMenu(e, {
          id: item.id,
          kind: 'artist',
          name: item.name,
          avatarRaw: item.avatar_raw,
        })
      }
      className="art-related-card"
    >
      <Avatar src={imageProxyUrl(item.avatar_raw, 't200x200')} alt={item.name} size={78} />
      <p className="art-related-card__name">{item.name}</p>
      {item.country && (
        <span className="art-related-card__country">
          <GlobeIcon size={10} />
          <span>{item.country}</span>
        </span>
      )}
      <div className="art-related-card__bar">
        <div className="art-related-card__fill" style={{ width: `${item.affinity_pct}%` }} />
      </div>
      <span className="art-related-card__aff">
        {t('artAffinity')} {item.affinity_pct}%
      </span>
    </button>
  );
});

export const ArtistRelatedPanel = memo(function ArtistRelatedPanel() {
  const t = useT();
  const related = useSlice('ui.artist_related', (v) => v);
  if (!related || related.items.length === 0) {
    return <Empty icon={<UsersIcon size={22} />} title={t('artNoRelated')} />;
  }
  return (
    <div className="art-related-grid">
      {related.items.map((item) => (
        <RelatedArtistTile key={item.id} item={item} />
      ))}
    </div>
  );
});
