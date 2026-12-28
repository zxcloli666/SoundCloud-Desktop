import type {
  ChatConv,
  ChatDesktopOs,
  ChatDeviceErrorCode,
  ChatErrorCode,
  ChatRelativeTime,
  ChatRowTimeKind,
  ChatRowTimeView,
  ChatSoonTimeView,
  ChatSpanPart,
  ChatSpanUnit,
  KeyStorage,
  Language,
  ResetPlan,
} from '../core/gen/rpc';
import type { MessageKey } from '../i18n';
import { navigate } from '../router';

const dateCache = new Map<string, Intl.DateTimeFormat>();
const relCache = new Map<string, Intl.RelativeTimeFormat>();

function dtf(lang: string, key: string, opts: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
  const id = `${lang}:${key}`;
  let cached = dateCache.get(id);
  if (!cached) {
    cached = new Intl.DateTimeFormat(lang, opts);
    dateCache.set(id, cached);
  }
  return cached;
}

function rtf(lang: string): Intl.RelativeTimeFormat {
  let cached = relCache.get(lang);
  if (!cached) {
    cached = new Intl.RelativeTimeFormat(lang, { numeric: 'auto', style: 'short' });
    relCache.set(lang, cached);
  }
  return cached;
}

export function formatRowTimeAt(
  at: number | undefined,
  kind: ChatRowTimeKind | undefined,
  lang: Language,
): string {
  if (!at || at <= 0 || !kind) return '';
  const date = new Date(at);
  switch (kind) {
    case 'clock':
      return dtf(lang, 'clock', { hour: '2-digit', minute: '2-digit' }).format(date);
    case 'weekday':
      return dtf(lang, 'weekday', { weekday: 'short' }).format(date);
    case 'day':
      return dtf(lang, 'day', { day: 'numeric', month: 'short' }).format(date);
    case 'date':
      return dtf(lang, 'date', { day: '2-digit', month: '2-digit', year: '2-digit' }).format(date);
  }
}

export function formatRowTime(time: ChatRowTimeView | undefined, lang: Language): string {
  return formatRowTimeAt(time?.at, time?.kind, lang);
}

export function formatNewsDate(at: number | undefined, lang: Language): string {
  if (!at || at <= 0) return '';
  const date = new Date(at);
  const sameYear = date.getFullYear() === new Date().getFullYear();
  return dtf(
    lang,
    sameYear ? 'newsDay' : 'newsDate',
    sameYear
      ? { day: 'numeric', month: 'short' }
      : { day: 'numeric', month: 'short', year: 'numeric' },
  ).format(date);
}

export function formatSoonTime(soon: ChatSoonTimeView, lang: Language): string {
  const date = new Date(soon.at);
  const clock = dtf(lang, 'clock', { hour: '2-digit', minute: '2-digit' }).format(date);
  if (soon.kind === 'clock') return clock;
  if (soon.kind === 'tomorrow_clock') {
    return `${rtf(lang).format(1, 'day')}, ${clock}`;
  }
  return dtf(lang, 'soon', {
    day: 'numeric',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
  }).format(date);
}

const SPAN_KEY: Record<ChatSpanUnit, MessageKey> = {
  day: 'chDevSpanD',
  hour: 'chDevSpanH',
  minute: 'chDevSpanM',
};

export function formatSpanPart(
  t: (k: MessageKey, v?: Record<string, string | number>) => string,
  part: ChatSpanPart,
): string {
  return t(SPAN_KEY[part.unit], { count: part.count });
}

export function formatSpanParts(
  t: (k: MessageKey, v?: Record<string, string | number>) => string,
  parts: ReadonlyArray<ChatSpanPart>,
): string {
  return parts.map((part) => formatSpanPart(t, part)).join(' ');
}

export function formatRelativeTime(
  t: (k: MessageKey) => string,
  lang: Language,
  rel: ChatRelativeTime,
): string {
  switch (rel.kind) {
    case 'now':
      return t('chDevSeenNow');
    case 'minutes':
      return rtf(lang).format(-rel.count, 'minute');
    case 'hours':
      return rtf(lang).format(-rel.count, 'hour');
    case 'days':
      return rtf(lang).format(-rel.count, 'day');
    case 'date':
      return dtf(lang, 'seenDate', { day: 'numeric', month: 'short', year: 'numeric' }).format(
        rel.at,
      );
    case 'today_clock': {
      const clock = dtf(lang, 'clock', { hour: '2-digit', minute: '2-digit' }).format(rel.at);
      return `${rtf(lang).format(0, 'day')}, ${clock}`;
    }
    case 'date_time':
      return dtf(lang, 'added', {
        day: 'numeric',
        month: 'short',
        hour: '2-digit',
        minute: '2-digit',
      }).format(rel.at);
  }
}

export function formatExactTime(lang: Language, at: number): string {
  return dtf(lang, 'exact', { dateStyle: 'medium', timeStyle: 'short' }).format(at);
}

export function unreadLabel(count: number): string {
  return count > 99 ? '99+' : String(count);
}

export const STAR_CHAT_ID = '00000000-0000-7000-8000-737461726368';
export const STAR_CHAT_TITLE = 'STAR Club';

export function convTitle(
  conv: (Pick<ChatConv, 'kind' | 'title'> & { id?: string }) | undefined,
  t: (k: MessageKey) => string,
): string {
  if (!conv) return t('chUnknown');
  if (conv.id === STAR_CHAT_ID) return STAR_CHAT_TITLE;
  if (conv.kind === 'self') return t('chSaved');
  if (conv.kind === 'public') return t('chPubTitle');
  if (conv.title?.trim()) return conv.title.trim();
  return conv.kind === 'group' ? t('chUntitledGroup') : t('chUnknown');
}

const CHAT_ERROR_KEY: Record<ChatErrorCode, MessageKey> = {
  unavailable: 'chErrUnavailable',
  request_limit: 'chErrRequestLimit',
  too_young: 'chErrTooYoung',
  send_limited: 'chErrSendLimited',
  slow_mode: 'chErrSlowMode',
  busy: 'chErrBusy',
  offline: 'chErrOffline',
  disabled: 'chErrDisabled',
  send_paused: 'chErrSendPaused',
  muted: 'chErrMuted',
  not_member: 'chErrNotMember',
  generic: 'chErrGeneric',
};

export function chatErrorKey(code: ChatErrorCode): MessageKey {
  return CHAT_ERROR_KEY[code];
}

const DEVICE_ERROR_KEY: Record<ChatDeviceErrorCode, MessageKey> = {
  too_young: 'chDevErrTooYoung',
  not_found: 'chDevErrNotFound',
  offline: 'chDevErrOffline',
  busy: 'chDevErrBusy',
  revoked: 'chDevErrRevoked',
  disabled: 'chDevErrDisabled',
  generic: 'chDevErrGeneric',
};

export function deviceErrorKey(code: ChatDeviceErrorCode): MessageKey {
  return DEVICE_ERROR_KEY[code];
}

export function keychainBodyKey(
  reason: 'keychain_denied' | 'keychain_unavailable',
  storage: KeyStorage,
  os: ChatDesktopOs,
): MessageKey {
  if (reason === 'keychain_unavailable') {
    if (storage === 'file') return 'chKcUnavailFile';
    if (os === 'macos') return 'chKcUnavailMac';
    if (os === 'windows') return 'chKcUnavailWin';
    return 'chKcUnavailLinux';
  }
  if (os === 'macos') return 'chKcMac';
  if (os === 'windows') return 'chKcWin';
  return 'chKcLinux';
}

export function resetWhereKey(plan: ResetPlan, os: ChatDesktopOs): MessageKey {
  if (plan === 'probe') return 'chKcResetProbe';
  if (plan === 'file') {
    if (os === 'macos') return 'chKcResetFileMac';
    if (os === 'windows') return 'chKcResetFileWin';
    return 'chKcResetFileLinux';
  }
  if (os === 'macos') return 'chKcResetOsMac';
  if (os === 'windows') return 'chKcResetOsWin';
  return 'chKcResetOsLinux';
}

export function keyStorageKey(storage: KeyStorage, os: ChatDesktopOs): MessageKey {
  if (storage === 'file') return 'chSetKeysFile';
  if (os === 'macos') return 'chSetKeysOsMac';
  if (os === 'windows') return 'chSetKeysOsWin';
  return 'chSetKeysOsLinux';
}

export function profileRoute(userId: string): string | null {
  const clean = userId.trim();
  if (!clean) return null;
  let urn: string;
  if (clean.startsWith('soundcloud:users:') || clean.startsWith('scd:users:')) {
    urn = clean;
  } else if (clean.startsWith('scd_')) {
    urn = `scd:users:${clean}`;
  } else {
    urn = `soundcloud:users:${clean}`;
  }
  return `/user/${encodeURIComponent(urn)}`;
}

export function openUserProfile(userId: string): void {
  const route = profileRoute(userId);
  if (route) navigate(route);
}
