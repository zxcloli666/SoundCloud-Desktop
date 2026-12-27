import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryReleaseAlbumItem } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  ChevronRightIcon,
  DiscIcon,
  formatRelativeAge,
  imageProxyUrl,
  PauseIcon,
  PlayIcon,
  SafeImg,
} from '../ui';

function releaseTypeKey(kind: string): MessageKey {
  switch (kind) {
    case 'ep':
      return 'libKindEp';
    case 'single':
      return 'libKindSingle';
    case 'compilation':
      return 'libKindCompilation';
    default:
      return 'libKindAlbum';
  }
}

export const ReleaseAlbumCard = memo(function ReleaseAlbumCard({
  album,
  lead = false,
}: {
  album: LibraryReleaseAlbumItem;
  lead?: boolean;
}) {
  const t = useT();
  const active = useSlice('player.now', (n) =>
    Boolean(n?.track && album.track_urns.includes(n.track)),
  );
  const playing = useSlice('player.now', (n) =>
    Boolean(n?.playing && n.track && album.track_urns.includes(n.track)),
  );
  const cover = imageProxyUrl(album.cover_raw, lead ? 't500x500' : 't200x200');
  const when = formatRelativeAge(album.age);
  const typeLabel = t(releaseTypeKey(album.release_type));
  const count = album.track_count || album.available_track_count;
  const badgeText = count > 0 ? `${typeLabel} · ${t('libTracksCount', { count })}` : typeLabel;

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_release_album', {
      album_id: album.album_id ?? undefined,
      sc_playlist_urn: album.sc_playlist_urn ?? undefined,
    }).catch(() => {});
  }, [album.album_id, album.sc_playlist_urn]);

  const onOpen = useCallback(() => {
    if (album.route) navigate(album.route);
  }, [album.route]);

  const onOpenArtist = useCallback(() => {
    if (album.artist_route) navigate(album.artist_route);
  }, [album.artist_route]);

  const cls = [
    lead ? 'lib-fresh-lead lib-fresh-album-lead' : 'lib-fresh-album-row',
    active && 'is-active',
    album.heard && !active && 'is-heard',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div className={cls}>
      <button
        type="button"
        onClick={onPlay}
        className={lead ? 'lib-fresh-lead__art' : 'lib-fresh-album-row__art'}
        data-ui="artwork"
      >
        <SafeImg
          src={cover}
          alt={album.title}
          decoding="async"
          className="lib-fresh-lead__img"
          fallback={
            <span className="lib-fresh-lead__fallback" aria-hidden="true">
              <DiscIcon size={lead ? 28 : 20} />
            </span>
          }
        />
        <span
          data-scheme="dark"
          className={playing ? 'lib-fresh-lead__ov is-playing' : 'lib-fresh-lead__ov'}
        >
          <span className={lead ? 'lib-fresh-lead__btn' : 'lib-fresh-album-row__btn'}>
            {playing ? <PauseIcon size={lead ? 16 : 14} /> : <PlayIcon size={lead ? 16 : 14} />}
          </span>
        </span>
      </button>

      <div className="lib-fresh-lead__info">
        <div className="lib-fresh-lead__meta">
          <span className={album.heard ? 'lib-fresh-pill is-heard' : 'lib-fresh-pill'}>
            {album.heard ? t('homeReleaseHeard') : t('libFreshNew')}
          </span>
          <span className="lib-fresh-type-chip">{badgeText}</span>
          {when && <span className="lib-fresh-age">{when}</span>}
        </div>
        <button
          type="button"
          data-ui="track-title"
          onClick={onOpen}
          className={lead ? 'lib-fresh-lead__title' : 'lib-fresh-album-row__title'}
        >
          {album.title}
        </button>
        <button
          type="button"
          data-ui="artist-name"
          onClick={album.artist_route ? onOpenArtist : onOpen}
          className="lib-fresh-lead__artist"
        >
          {album.artist_name}
        </button>
      </div>

      {album.route && (
        <button type="button" onClick={onOpen} className="lib-fresh-open-btn">
          <span>{t('releasesOpen')}</span>
          <ChevronRightIcon size={13} />
        </button>
      )}
    </div>
  );
});
