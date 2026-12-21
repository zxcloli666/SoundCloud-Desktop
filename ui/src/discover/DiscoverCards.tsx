import { type CSSProperties, memo, useCallback, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type { AlbumKind, DiscoverAlbumCard, DiscoverArtistCard } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { navigate } from '../router';
import {
  CheckIcon,
  DiscIcon,
  formatCount,
  formatTime,
  HeadphonesIcon,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
  StarIcon,
  UserIcon,
} from '../ui';
import './DiscoverCards.css';
import './DiscoverArtistCard.css';

export const ALBUM_CARD_TEXT = 72;
export const ARTIST_CARD_HEIGHT = 236;

const KIND_KEY: Record<AlbumKind, MessageKey> = {
  album: 'discAlbumKindAlbum',
  ep: 'discAlbumKindEp',
  single: 'discAlbumKindSingle',
  compilation: 'discAlbumKindCompilation',
};

const RECENT_DATE_WINDOW_MS = 180 * 86_400_000;

function formatReleaseDate(raw: string | null | undefined, lang: string): string | null {
  if (!raw) return null;
  const parts = raw.split('-').map(Number);
  const year = parts[0];
  const month = parts[1];
  const day = parts[2];
  if (!year || !month || !day) return null;
  const dt = new Date(year, month - 1, day);
  if (Math.abs(Date.now() - dt.getTime()) < RECENT_DATE_WINDOW_MS) {
    return new Intl.DateTimeFormat(lang, { day: 'numeric', month: 'short' }).format(dt);
  }
  return String(year);
}

export const AlbumGridCard = memo(function AlbumGridCard({ album }: { album: DiscoverAlbumCard }) {
  const t = useT();
  const lang = useLang();
  const cover = imageProxyUrl(album.cover_raw, 't300x300');
  const active = useSlice(
    'player.queue',
    (q) => q?.context?.kind === 'album' && q.context.id === album.id,
  );
  const playing = useSlice('player.now', (n) => Boolean(active && n?.playing));
  const dateLabel = useMemo(
    () => formatReleaseDate(album.release_date, lang) ?? album.release_year ?? null,
    [album.release_date, album.release_year, lang],
  );
  const facts = [
    t('discTracksCount', { count: album.track_count }),
    album.total_duration_ms > 0 ? formatTime(album.total_duration_ms / 1000) : null,
    dateLabel,
  ].filter(Boolean);

  const onPlay = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      void rpc('ui.discover_play_album', { id: album.id }).catch(() => {});
    },
    [album.id],
  );

  const cardCls = ['ds-al-card', active && 'is-active', playing && 'is-playing']
    .filter(Boolean)
    .join(' ');

  return (
    <div
      data-ui="playlist-card"
      data-active={active ? 'true' : undefined}
      role="button"
      tabIndex={0}
      className={cardCls}
      onClick={() => navigate(`/album/${encodeURIComponent(album.id)}`)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          navigate(`/album/${encodeURIComponent(album.id)}`);
        }
      }}
    >
      <div className="ds-al-card__art">
        <SafeImg
          data-ui="artwork"
          src={cover}
          alt=""
          decoding="async"
          loading="lazy"
          draggable={false}
          fallback={
            <span className="ds-al-card__fb">
              <DiscIcon size={30} />
            </span>
          }
        />
        <span data-scheme="dark" className="ds-al-card__kind">
          {t(KIND_KEY[album.kind])}
        </span>
        {album.star && (
          <span data-scheme="dark" className="ds-al-card__star">
            <StarIcon size={11} filled />
          </span>
        )}
        <button
          type="button"
          data-ui="play-button"
          className={playing ? 'ds-al-card__play is-playing' : 'ds-al-card__play'}
          aria-pressed={playing}
          aria-label={playing ? t('pause') : t('play')}
          onClick={onPlay}
        >
          {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
        </button>
      </div>
      <span className="ds-al-card__title">{album.title}</span>
      <span className="ds-al-card__artist">{album.artist_name}</span>
      <span className="ds-al-card__facts">{facts.join(' · ')}</span>
    </div>
  );
});

export const ArtistGridCard = memo(function ArtistGridCard({
  artist,
}: {
  artist: DiscoverArtistCard;
}) {
  const t = useT();
  const avatar = imageProxyUrl(artist.avatar_raw, 't300x300');
  const ring = artist.aura_orbs;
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
      void rpc('ui.discover_play_artist', { id: artist.id }).catch(() => {});
    },
    [artist.id],
  );

  return (
    <div
      data-ui="track-card"
      role="button"
      tabIndex={0}
      className="ds-ar-card"
      onClick={() => navigate(`/artist/${encodeURIComponent(artist.id)}`)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          navigate(`/artist/${encodeURIComponent(artist.id)}`);
        }
      }}
    >
      <div className="ds-ar-card__avatar-wrap">
        {ring ? (
          <div className="ds-ar-card__aura" style={ringStyle}>
            <SafeImg
              data-ui="artwork"
              src={avatar}
              alt=""
              decoding="async"
              loading="lazy"
              draggable={false}
              fallback={
                <span className="ds-ar-card__fb">
                  <UserIcon size={26} />
                </span>
              }
            />
          </div>
        ) : (
          <span className="ds-ar-card__avatar">
            <SafeImg
              data-ui="artwork"
              src={avatar}
              alt=""
              decoding="async"
              loading="lazy"
              draggable={false}
              fallback={<UserIcon size={26} />}
            />
          </span>
        )}
        {artist.star && (
          <span data-scheme="dark" className="ds-ar-card__star">
            <StarIcon size={11} filled />
          </span>
        )}
        <button
          type="button"
          data-ui="play-button"
          className="ds-ar-card__play"
          aria-label={artist.name}
          onClick={onPlay}
        >
          <PlayIcon size={12} />
        </button>
      </div>

      <div className="ds-ar-card__name-row">
        <span className="ds-ar-card__name">{artist.name}</span>
        {artist.verified && (
          <span className="ds-ar-card__verified" title={t('discVerified')}>
            <CheckIcon size={9} />
          </span>
        )}
      </div>

      <div className="ds-ar-card__meta">
        <span className="ds-ar-card__meta-item">
          <HeadphonesIcon size={10} />
          {formatCount(artist.monthly_listeners)}
        </span>
        {artist.country && <span className="ds-ar-card__meta-item">{artist.country}</span>}
      </div>

      {artist.tags.length > 0 && (
        <div className="ds-ar-card__tags">
          {artist.tags.slice(0, 2).map((tag) => (
            <span key={tag} className="ds-ar-card__tag">
              {tag}
            </span>
          ))}
        </div>
      )}

      <div className="ds-ar-card__foot">
        <span className="ds-ar-card__stat">
          <MusicNoteIcon size={10} />
          <strong>{formatCount(artist.tracks_primary)}</strong>
        </span>
        {artist.tracks_featured > 0 && (
          <span className="ds-ar-card__stat">
            <StarIcon size={10} filled={false} />
            <strong>{formatCount(artist.tracks_featured)}</strong>
          </span>
        )}
        <span className="ds-ar-card__stat">
          <DiscIcon size={10} />
          <strong>{formatCount(artist.albums_count)}</strong>
        </span>
        <span className="ds-ar-card__trend">
          {t('discTrendValue', { value: artist.trend_pct })}
        </span>
      </div>
    </div>
  );
});
