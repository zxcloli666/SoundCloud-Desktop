import type { LocalTrackItem, TrackEntity } from '../core/gen/rpc';

const IMAGES_UPSTREAM = 'https://images.scnative.dev';

export function imageProxyUrl(raw: string | null | undefined, size = 't200x200'): string | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  if (!trimmed) return null;
  if (trimmed.startsWith('/m/') || trimmed.startsWith('data:') || trimmed.startsWith('blob:')) {
    return trimmed;
  }
  const sized = trimmed.replace(/-large\.(jpg|jpeg|png|webp)(\?|$)/i, `-${size}.$1$2`);
  try {
    const payload = encodeURIComponent(btoa(JSON.stringify([sized, IMAGES_UPSTREAM])));
    return `/m/img/${payload}`;
  } catch {
    return null;
  }
}

export type DisplayTrack = {
  title: string;
  artist: string;
  cover: string | null;
  durationSec: number;
};

export function resolveTrackDisplay(
  track: TrackEntity | undefined,
  local: LocalTrackItem | undefined,
  fallbackTitle: string,
): DisplayTrack {
  if (track) {
    const title = track.display.title.trim() || track.title.trim() || fallbackTitle;
    const artist = track.display.artist_line.trim() || track.user.username.trim();
    const cover = imageProxyUrl(track.artwork_url ?? track.user.avatar_url);
    return {
      title,
      artist,
      cover,
      durationSec: track.duration > 0 ? track.duration / 1000 : 0,
    };
  }
  if (local) {
    const title = local.track.title.trim() || local.file_name || fallbackTitle;
    const artist = (local.artist ?? local.track.user.username ?? '').trim();
    const cover = imageProxyUrl(local.track.artwork_url);
    const ms = local.duration_ms ?? local.track.duration;
    return {
      title,
      artist,
      cover,
      durationSec: ms > 0 ? ms / 1000 : 0,
    };
  }
  return {
    title: fallbackTitle,
    artist: '',
    cover: null,
    durationSec: 0,
  };
}
