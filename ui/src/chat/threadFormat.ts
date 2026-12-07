import type {
  ChatDesktopOs,
  ChatPublicLogRowView,
  ChatThreadClockView,
  Language,
  SystemEvent,
} from '../core/gen/rpc';
import type { MessageKey } from '../i18n';
import { formatSoonTime } from './format';

const pluralCache = new Map<string, Intl.PluralRules>();
const dateCache = new Map<string, Intl.DateTimeFormat>();
const compactCache = new Map<string, Intl.NumberFormat>();

type Translate = (key: MessageKey, vars?: Record<string, string | number>) => string;

function pluralCategory(lang: Language, count: number): 'one' | 'few' | 'other' {
  let pr = pluralCache.get(lang);
  if (!pr) {
    pr = new Intl.PluralRules(lang);
    pluralCache.set(lang, pr);
  }
  const cat = pr.select(count);
  if (cat === 'one') return 'one';
  if (cat === 'few') return 'few';
  return 'other';
}

export function pluralKey(
  lang: Language,
  count: number,
  one: MessageKey,
  few: MessageKey,
  other: MessageKey,
): MessageKey {
  const cat = pluralCategory(lang, count);
  if (cat === 'one') return one;
  if (cat === 'few') return few;
  return other;
}

export function tPlural(
  t: Translate,
  lang: Language,
  count: number,
  one: MessageKey,
  few: MessageKey,
  other: MessageKey,
  extra?: Record<string, string | number>,
): string {
  return t(pluralKey(lang, count, one, few, other), { count, ...extra });
}

function dtf(lang: string, key: string, opts: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
  const id = `${lang}:${key}`;
  let cached = dateCache.get(id);
  if (!cached) {
    cached = new Intl.DateTimeFormat(lang, opts);
    dateCache.set(id, cached);
  }
  return cached;
}

export function formatMsgClock(ts: number, lang: Language): string {
  if (!ts) return '';
  return dtf(lang, 'clock', { hour: '2-digit', minute: '2-digit' }).format(ts);
}

export function formatDayHeading(
  dayKey: string,
  clock: ChatThreadClockView | undefined,
  t: Translate,
  lang: Language,
): string {
  if (clock && dayKey === clock.todayKey) return t('chThDayToday');
  if (clock && dayKey === clock.yesterdayKey) return t('chThDayYesterday');
  const [y, m, d] = dayKey.split('-').map(Number);
  if (!y || !m || !d) return dayKey;
  const date = new Date(y, m - 1, d);
  const sameYear = clock ? y === clock.thisYear : date.getFullYear() === new Date().getFullYear();
  return dtf(
    lang,
    sameYear ? 'daySameYear' : 'dayWithYear',
    sameYear
      ? { day: 'numeric', month: 'long' }
      : { day: 'numeric', month: 'long', year: 'numeric' },
  ).format(date);
}

export function formatTtlLabel(ttlS: number | null, t: Translate): string {
  if (!ttlS || ttlS <= 0) return t('chThTtlOff');
  if (ttlS === 3600) return t('chThTtl1h');
  if (ttlS === 86400) return t('chThTtl1d');
  if (ttlS === 604800) return t('chThTtl1w');
  return t('chThTtlCustom', { hours: Math.max(1, Math.round(ttlS / 3600)) });
}

export function formatTtlShort(ttlS: number | null, t: Translate): string {
  if (!ttlS || ttlS <= 0) return '';
  if (ttlS === 3600) return t('chThTtlShort1h');
  if (ttlS === 86400) return t('chThTtlShort1d');
  if (ttlS === 604800) return t('chThTtlShort1w');
  return t('chThTtlCustom', { hours: Math.max(1, Math.round(ttlS / 3600)) });
}

export function formatExpiryLeft(
  expiresAt: number | null,
  expiryNowMs: number,
  t: Translate,
): string | null {
  if (!expiresAt || expiryNowMs <= 0) return null;
  const leftMs = Math.max(0, expiresAt - expiryNowMs);
  const mins = Math.max(1, Math.ceil(leftMs / 60_000));
  if (mins < 60) return t('chDevSpanM', { count: mins });
  const hrs = Math.ceil(mins / 60);
  if (hrs < 24) return t('chDevSpanH', { count: hrs });
  const days = Math.ceil(hrs / 24);
  return t('chDevSpanD', { count: days });
}

export function formatSlowLabel(seconds: number, t: Translate): string {
  if (seconds <= 0) return t('chPubSlowOff');
  if (seconds >= 60 && seconds % 60 === 0) {
    return t('chPubSlowMinutes', { value: Math.round(seconds / 60) });
  }
  return t('chPubSlowSeconds', { value: seconds });
}

export function formatDurationLabel(seconds: number, t: Translate, lang: Language): string {
  if (seconds >= 3600 && seconds % 3600 === 0) {
    const h = Math.round(seconds / 3600);
    return tPlural(t, lang, h, 'chPubDurHoursOne', 'chPubDurHoursFew', 'chPubDurHoursOther');
  }
  if (seconds >= 60 && seconds % 60 === 0) {
    const m = Math.round(seconds / 60);
    return tPlural(t, lang, m, 'chPubDurMinutesOne', 'chPubDurMinutesFew', 'chPubDurMinutesOther');
  }
  return tPlural(
    t,
    lang,
    seconds,
    'chPubDurSecondsOne',
    'chPubDurSecondsFew',
    'chPubDurSecondsOther',
  );
}

export function formatSystemRow(
  row: SystemEvent,
  t: Translate,
  lang: Language,
  resolvedName?: string | null,
): string {
  const name =
    row.name?.trim() || resolvedName?.trim() || row.track?.title?.trim() || t('chThSomeone');
  switch (row.kind) {
    case 'ttl':
      return row.ttlS && row.ttlS > 0
        ? t('chThSysTtlOn', { ttl: formatTtlLabel(row.ttlS, t) })
        : t('chThSysTtlOff');
    case 'created':
      return t('chThSysCreated');
    case 'joined':
      return t('chThSysJoined', { name });
    case 'left':
      return t('chThSysLeft', { name });
    case 'added':
      return t('chThSysAdded', { name });
    case 'removed':
      return t('chThSysRemoved', { name });
    case 'kicked':
      return t('chThSysKicked', { name });
    case 'banned':
      return t('chThSysBanned', { name });
    case 'muted':
      return row.until
        ? t('chThSysMutedUntil', { name, time: formatMsgClock(row.until, lang) })
        : t('chThSysMuted', { name });
    case 'renamed':
      return t('chThSysRenamed', { name });
    case 'handoff':
      return t('chThSysHandoff', { name });
    case 'track':
      return t('chThSysTrack', { name: row.track?.title?.trim() || name });
    case 'role':
      if (row.role === 'owner') return t('chThSysRoleOwner', { name });
      if (row.role === 'admin') {
        return t('chThSysRoleAdmin', { name });
      }
      return t('chThSysRoleMember', { name });
    case 'moderator':
      return row.on ? t('chPubToastModOn', { name }) : t('chPubToastModOff', { name });
    default:
      return t('chThSysOther');
  }
}

export function formatPublicLogText(
  row: ChatPublicLogRowView,
  t: Translate,
  lang: Language,
): string {
  const { entry } = row;
  const by = entry.by.name || t('chThSomeone');
  const user = entry.user?.name || t('chThSomeone');
  switch (entry.action) {
    case 'mute': {
      const dur = entry.seconds
        ? formatDurationLabel(entry.seconds, t, lang)
        : row.until
          ? formatSoonTime(row.until, lang)
          : '';
      return t('chPubLogMute', { by, user, duration: dur });
    }
    case 'unmute':
      return t('chPubLogUnmute', { by, user });
    case 'ban':
      return t('chPubLogBan', { by, user });
    case 'unban':
      return t('chPubLogUnban', { by, user });
    case 'delete':
      return t('chPubLogDelete', { by, user });
    case 'moderator_add':
      return t('chPubLogModAdd', { by, user });
    case 'moderator_remove':
      return t('chPubLogModRemove', { by, user });
    case 'slow_mode':
      return entry.seconds && entry.seconds > 0
        ? t('chPubLogSlowMode', { by, value: formatSlowLabel(entry.seconds, t) })
        : t('chPubLogSlowOff', { by });
    default:
      return t('chPubLogOther', { by, action: entry.action });
  }
}

const SENDER_HUES = [18, 38, 152, 198, 218, 268, 312, 344];

export function senderColor(senderId: string): string {
  let hash = 0;
  for (let i = 0; i < senderId.length; i += 1) {
    hash = (hash * 31 + senderId.charCodeAt(i)) | 0;
  }
  const hue = SENDER_HUES[Math.abs(hash) % SENDER_HUES.length];
  return `color-mix(in srgb, hsl(${hue} 80% 56%) 84%, rgb(var(--ink)))`;
}

export function osEmojiShortcut(os: ChatDesktopOs | undefined): string {
  if (os === 'macos') return '⌃ ⌘ Space';
  if (os === 'windows') return 'Win .';
  return 'Ctrl .';
}

export function formatMsClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  if (h > 0) {
    return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }
  return `${m}:${String(s).padStart(2, '0')}`;
}

export function formatCompactNumber(n: number, lang: Language): string {
  let nf = compactCache.get(lang);
  if (!nf) {
    nf = new Intl.NumberFormat(lang, { notation: 'compact', maximumFractionDigits: 1 });
    compactCache.set(lang, nf);
  }
  return nf.format(n);
}
