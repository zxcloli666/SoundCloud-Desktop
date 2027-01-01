import type { LocalTrackItem, TrackEntity } from '../core/gen/rpc';
import { isMobileUi } from '../core/mobile';

export const IMAGE_UPSTREAM = 'https://images.scnative.dev';
export const IMAGE_FALLBACK_UPSTREAM = 'https://images.scnative.space';
const IMAGES_UPSTREAMS = [IMAGE_UPSTREAM, IMAGE_FALLBACK_UPSTREAM];

export function imageProxyUrl(
  raw: string | null | undefined,
  size = 't200x200',
  upstream = IMAGE_UPSTREAM,
): string | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  if (!trimmed) return null;
  if (trimmed.startsWith('/m/') || trimmed.startsWith('data:') || trimmed.startsWith('blob:')) {
    return trimmed;
  }
  const sized = trimmed.replace(
    /-(?:large|t\d+x\d+|small|badge|crop|mini|tiny|original)\.(jpg|jpeg|png|webp)(\?|$)/i,
    `-${size}.$1$2`,
  );
  try {
    const host = trimmed.match(/^https?:\/\/([^/?#]+)/i)?.[1]?.toLowerCase() ?? '';
    const relayedStorage =
      host.startsWith('storage') &&
      (host.endsWith('.scnative.dev') || host.endsWith('.scnative.space'));
    if (isMobileUi() && !relayedStorage) {
      // Android WebView loads SoundCloud images directly from our mirror (same
      // path the native notification cover loader uses). Storage/user-media
      // URLs still need the local proxy, which routes them through relays.
      return `${upstream}/x-target/${encodeURIComponent(btoa(sized))}`;
    }
    const payload = encodeURIComponent(btoa(JSON.stringify([sized, ...IMAGES_UPSTREAMS])));
    return `/m/img/${payload}`;
  } catch {
    return null;
  }
}

const SIZE_SUFFIX =
  /-(?:large|t\d+x\d+|small|badge|crop|mini|tiny|original)\.(jpg|jpeg|png|webp)(\?|$)/i;

function swapSize(url: string, size: string): string {
  return url.replace(SIZE_SUFFIX, `-${size}.$1$2`);
}

/** Rewrite a proxied image URL (mobile mirror or desktop proxy) to another size. */
export function imageProxyVariant(url: string | null | undefined, size: string): string | null {
  if (!url) return null;
  if (url.startsWith('/m/img/')) {
    try {
      const raw = JSON.parse(atob(decodeURIComponent(url.slice('/m/img/'.length))));
      if (Array.isArray(raw) && typeof raw[0] === 'string') {
        const next = [...raw];
        next[0] = swapSize(raw[0], size);
        return `/m/img/${encodeURIComponent(btoa(JSON.stringify(next)))}`;
      }
    } catch {}
    return url;
  }
  const xIdx = url.indexOf('/x-target/');
  if (xIdx >= 0) {
    try {
      const prefix = url.slice(0, xIdx + '/x-target/'.length);
      const sized = atob(decodeURIComponent(url.slice(xIdx + '/x-target/'.length)));
      const next = swapSize(sized, size);
      if (next !== sized) return `${prefix}${encodeURIComponent(btoa(next))}`;
    } catch {}
    return url;
  }
  if (url.startsWith('/m/') || url.startsWith('data:') || url.startsWith('blob:')) return url;
  return swapSize(url, size);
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
