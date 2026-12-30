export const NEWS_LIMITS = {
  mediaBytes: 1_048_576,
  mediaWarnBytes: 524_288,
  mediaTotalBytes: 3_145_728,
  mediaCountChat: 4,
  mediaCountAnnounce: 1,
  mediaCountBanner: 0,
  mediaMaxSide: 4096,
  mediaWarnSide: 1920,
  actionsCountBanner: 1,
  actionsCountDefault: 3,
  indexBytes: 1_048_576,
  urlChars: 2048,
};

export const TEXT_LIMITS = {
  title: 80,
  summary: 160,
  body: 4000,
  bannerBody: 200,
  badge: 24,
  alt: 160,
  label: 32,
  reason: 200,
};

export const NEWS_KINDS = ['chat', 'announce', 'banner'];
export const NEWS_LANGS = ['en', 'ru', 'tr', 'ko', 'pt', 'es', 'fr', 'uk', 'de', 'ar', 'zh'];
export const NEWS_OS = ['windows', 'macos', 'linux', 'android', 'ios'];
export const NEWS_ACCENTS = ['violet', 'amber', 'sky', 'emerald', 'rose', 'neutral'];
export const NEWS_TONES = ['info', 'feature', 'promo', 'warning', 'outage'];
export const NEWS_MEDIA_ROLES = ['hero', 'cover', 'inline'];
export const NEWS_ACTION_STYLES = ['primary', 'secondary', 'ghost'];
export const NEWS_SHOWCASE_THEMES = ['newyear', 'sale', 'spring', 'cyber', 'gold', 'custom'];
export const NEWS_SHOWCASE_EFFECTS = ['snow', 'confetti', 'sparks', 'petals', 'stars', 'none'];
export const NEWS_SHOWCASE_VISUALS = ['star-box-3d', 'none'];
export const NEWS_SHOWCASE_BOX_THEMES = ['newyear', 'pink_y2k', 'noir_gold', 'cyber'];
export const NEWS_SHOWCASE_ACTION_KINDS = ['star-box', 'star-buy', 'route'];
export const SHOWCASE_ROUTE = /^\/[A-Za-z0-9/_?=&-]{0,127}$/;

export const NEWS_STATIC_PAGES = [
  'home',
  'moments',
  'search',
  'library',
  'offline',
  'discover',
  'recap',
  'chats',
  'settings',
];
export const NEWS_PARAM_PAGES = [
  'librarySection',
  'track',
  'playlist',
  'user',
  'artist',
  'album',
];
export const NEWS_PAGES = [...NEWS_STATIC_PAGES, ...NEWS_PARAM_PAGES];
export const NEWS_LIBRARY_SECTIONS = [
  'likes',
  'playlists',
  'albums',
  'followings',
  'history',
  'releases',
];
export const NEWS_SETTINGS = [
  'general',
  'appearance',
  'audio',
  'voice',
  'chats',
  'account',
  'advanced',
  'network',
  'integrations',
  'storage',
  'video',
  'css',
  'about',
];
export const NEWS_THEME_MODES = ['view', 'try', 'install'];
export const NEWS_STAR_INTENTS = ['buy', 'extend', 'trial', 'gift', 'invite', 'confirm'];
export const NEWS_CLUSTERS = [
  'wave',
  'essence',
  'vibe',
  'neighbors',
  'deep',
  'forYou',
  'topArtists',
  'adjacent',
  'freshDrops',
  'sameVibe',
  'deepCuts',
  'sameArtist',
  'featuredWith',
  'fansAlso',
  'discover',
];

export const NEWS_ID = /^[a-z0-9][a-z0-9-]{2,62}[a-z0-9]$/;
export const NEWS_RESERVED_IDS = ['tools', 'schema'];
export const THEME_ID = /^[a-z0-9][a-z0-9-]{1,30}[a-z0-9]$/;
export const THEME_RESERVED_IDS = ['tools'];
export const MEDIA_NAME = /^[a-z0-9][a-z0-9_-]{0,47}\.(webp|png|jpg|jpeg|avif|gif)$/;
export const MEDIA_PATH = /^media\/[a-z0-9][a-z0-9_-]{0,47}\.(webp|png|jpg|jpeg|avif|gif)$/;
export const ACTION_ID = /^[a-z0-9][a-z0-9-]{0,31}$/;
export const SHA256 = /^[0-9a-f]{64}$/;
export const GIT_REV = /^[0-9a-f]{40}$/;
export const SEMVER = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
export const HEX_COLOR = /^#[0-9a-f]{6}$/;
export const UTC_TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;
export const TRACK_URN = /^soundcloud:tracks:[1-9]\d*$/;
export const PLAYLIST_URN =
  /^soundcloud:(?:playlists:[1-9]\d*|system-playlists:[A-Za-z0-9:_-]{1,64})$/;
export const USER_URN = /^soundcloud:users:[1-9]\d*$/;
export const ENTITY_ID = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;
export const ROOM_CODE = /^[A-Za-z0-9-]{3,32}$/;
export const HOST_ID = /^[A-Za-z0-9][A-Za-z0-9._:-]{0,63}$/;
export const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

const UNSAFE_SINGLE = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u;
const UNSAFE_BODY = /(?!\n)[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u;
const HTTP_SCHEME = /^https?:\x2f\x2f/;

export const isObject = (value) =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

export function charCount(text) {
  let count = 0;
  for (const _ of text) count++;
  return count;
}

export function isCleanText(text, max) {
  if (typeof text !== 'string') return false;
  const len = charCount(text);
  if (len < 1 || len > max) return false;
  return text === text.trim() && !UNSAFE_SINGLE.test(text);
}

export function isCleanBody(text, max) {
  if (typeof text !== 'string') return false;
  const len = charCount(text);
  if (len < 1 || len > max) return false;
  return text === text.trim() && !UNSAFE_BODY.test(text);
}

export function parseUtcMs(text) {
  if (typeof text !== 'string' || !UTC_TIME.test(text)) return null;
  const ms = Date.parse(text);
  if (Number.isNaN(ms)) return null;
  const normalized = new Date(ms).toISOString().replace('.000Z', 'Z');
  return normalized === text ? ms : null;
}

export function compareVersions(a, b) {
  const left = a.split('.');
  const right = b.split('.');
  for (let i = 0; i < 3; i++) {
    const x = left[i] ?? '';
    const y = right[i] ?? '';
    if (x.length !== y.length) return x.length < y.length ? -1 : 1;
    if (x !== y) return x < y ? -1 : 1;
  }
  return 0;
}

export function isHttpUrl(value) {
  if (typeof value !== 'string' || !isCleanText(value, NEWS_LIMITS.urlChars)) return false;
  if (!HTTP_SCHEME.test(value) || /\s/.test(value)) return false;
  try {
    const parsed = new URL(value);
    return (
      (parsed.protocol === 'http:' || parsed.protocol === 'https:') &&
      parsed.hostname.length > 0 &&
      parsed.username === '' &&
      parsed.password === ''
    );
  } catch {
    return false;
  }
}

export function canonicalJson(value) {
  if (Array.isArray(value)) {
    return `[${value.map((item) => canonicalJson(item)).join(',')}]`;
  }
  if (isObject(value)) {
    const entries = Object.keys(value)
      .filter((key) => value[key] !== undefined)
      .sort()
      .map((key) => `${JSON.stringify(key)}:${canonicalJson(value[key])}`);
    return `{${entries.join(',')}}`;
  }
  return JSON.stringify(value);
}
