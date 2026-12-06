import { type CSSProperties, memo, useCallback } from 'react';
import { rpc } from '../core';
import type { AlbumKind, DiscoverAlbumCard, DiscoverArtistCard } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import { DiscIcon, formatCount, imageProxyUrl, PlayIcon, UserIcon } from '../ui';
import './DiscoverSpotlightTiles.css';

const KIND_KEY: Record<AlbumKind, MessageKey> = {
  album: 'discAlbumKindAlbum',
  ep: 'discAlbumKindEp',
  single: 'discAlbumKindSingle',
  compilation: 'discAlbumKindCompilation',
};

export const SpotlightAlbumTile = memo(function SpotlightAlbumTile({
  album,
  lazy,
}: {
  album: DiscoverAlbumCard;
  lazy: boolean;
}) {
  const t = useT();
  const cover = imageProxyUrl(album.coverRaw, 't500x500');
  const badge = [t(KIND_KEY[album.kind]), album.releaseYear].filter(Boolean).join(' · ');

  const onPlay = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      void rpc('ui.discover_play_station_item', { tab: 'spotlight', id: album.id }).catch(() => {});
    },
    [album.id],
  );

  return (
    <div
      data-ui="playlist-card"
      data-scheme="dark"
      role="button"
      tabIndex={0}
      className="st-spot-al"
      onClick={() => navigate(`/album/${encodeURIComponent(album.id)}`)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          navigate(`/album/${encodeURIComponent(album.id)}`);
        }
      }}
    >
      {cover ? (
        <img
          data-ui="artwork"
          src={cover}
          alt=""
          decoding="async"
          loading={lazy ? 'lazy' : undefined}
          draggable={false}
          className="st-cov-img"
        />
      ) : (
        <span className="st-cov-fb">
          <DiscIcon size={34} />
        </span>
      )}
      <div className="st-cov-scrim" aria-hidden="true" />
      <div className="st-cov-top">
        <span className="st-spot-badge">{badge}</span>
      </div>
      <div className="st-spot-bot">
        <div className="st-spot-copy">
          <div className="st-spot-title">{album.title}</div>
          <div className="st-cov-sub">
            {album.artistName} · {t('discTracksCount', { count: album.trackCount })}
          </div>
        </div>
        <button
          type="button"
          data-ui="play-button"
          className="st-spot-fab"
          aria-label={album.title}
          onClick={onPlay}
        >
          <PlayIcon size={14} />
        </button>
      </div>
    </div>
  );
});

export const SpotlightArtistTile = memo(function SpotlightArtistTile({
  artist,
  lazy,
}: {
  artist: DiscoverArtistCard;
  lazy: boolean;
}) {
  const t = useT();
  const avatar = imageProxyUrl(artist.avatarRaw, 't300x300');
  const ring = artist.auraOrbs;
  const ringStyle = ring
    ? ({
        '--aura-1': ring[0],
        '--aura-2': ring[1],
        '--aura-3': ring[2],
      } as CSSProperties)
    : undefined;

  const onPlay = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      void rpc('ui.discover_play_station_item', { tab: 'spotlight', id: artist.id }).catch(
        () => {},
      );
    },
    [artist.id],
  );

  return (
    <div
      data-ui="track-card"
      role="button"
      tabIndex={0}
      className="st-spot-ar"
      onClick={() => navigate(`/artist/${encodeURIComponent(artist.id)}`)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          navigate(`/artist/${encodeURIComponent(artist.id)}`);
        }
      }}
    >
      <div className={ring ? 'st-aura-ring' : 'st-ar-plain'} style={ringStyle}>
        {avatar ? (
          <img
            data-ui="artwork"
            src={avatar}
            alt=""
            decoding="async"
            loading={lazy ? 'lazy' : undefined}
            draggable={false}
          />
        ) : (
          <span className="st-ar-fb">
            <UserIcon size={28} />
          </span>
        )}
      </div>
      <div className="st-spot-ar-name">{artist.name}</div>
      <div className="st-spot-ar-meta">
        {t('discPerMonth', { count: formatCount(artist.monthlyListeners) })}
        {artist.star ? ' · STAR' : ''}
      </div>
      <button
        type="button"
        data-ui="play-button"
        className="st-spot-ar-play"
        aria-label={artist.name}
        onClick={onPlay}
      >
        <PlayIcon size={12} />
      </button>
    </div>
  );
});
