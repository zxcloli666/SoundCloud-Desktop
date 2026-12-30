import type { PayPromo } from '../core/gen/rpc';
import { PROMO_CHROME } from './copy';
import { NY_2027_STAR_BOX_PROMO } from './presets';
import {
  PROMO_LOCALES,
  type PromoCopy,
  type PromoLocale,
  type PromoLocaleMap,
  type PromoShowcaseSpec,
  type PromoTarget,
} from './types';

export { parseRemotePromoCampaign, parseRemotePromoList } from './remote';

const DISMISS_PREFIX = 'scd.promoShowcase.dismissed.';
const DAY_MS = 86_400_000;

export function resolvePromoLocale(lang: string): PromoLocale {
  const clean = lang.trim().toLowerCase().split(/[-_]/)[0] ?? 'en';
  for (const locale of PROMO_LOCALES) {
    if (locale === clean) return locale;
  }
  return 'en';
}

export function pickPromoCopy(copy: PromoLocaleMap, lang: string): PromoCopy {
  const locale = resolvePromoLocale(lang);
  return copy[locale] ?? copy.en;
}

function compareSemver(a: string, b: string): number {
  const pa = a.split('.').map((part) => Number.parseInt(part, 10) || 0);
  const pb = b.split('.').map((part) => Number.parseInt(part, 10) || 0);
  for (let i = 0; i < 3; i++) {
    const diff = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (diff !== 0) return diff;
  }
  return 0;
}

function matchesTarget(
  target: PromoTarget | undefined,
  isStar?: boolean,
  appVersion?: string,
): boolean {
  if (!target) return true;
  if (target.starOnly && isStar === false) return false;
  if (target.nonStarOnly && isStar === true) return false;
  if (target.minAppVersion) {
    if (!appVersion) return false;
    const clean = appVersion.trim().replace(/^v/i, '').split('-')[0] ?? '';
    if (!/^\d+\.\d+\.\d+$/.test(clean) || compareSemver(clean, target.minAppVersion) < 0) {
      return false;
    }
  }
  return true;
}

export function resolveActiveShowcase(input: {
  nowSec: number;
  remoteSpecs?: ReadonlyArray<PromoShowcaseSpec>;
  remoteSpec?: PromoShowcaseSpec | null;
  livePromo?: PayPromo | null;
  fallback?: PromoShowcaseSpec | null;
  isStar?: boolean;
  appVersion?: string;
  isDismissed?: (id: string) => boolean;
}): PromoShowcaseSpec | null {
  const {
    nowSec,
    remoteSpecs,
    remoteSpec,
    livePromo,
    fallback = NY_2027_STAR_BOX_PROMO,
    isStar,
    appVersion,
    isDismissed,
  } = input;
  const dismissed = (id: string) => (isDismissed ? isDismissed(id) : false);

  const candidates = remoteSpecs ? [...remoteSpecs] : remoteSpec ? [remoteSpec] : [];
  candidates.sort((a, b) => (b.priority ?? 0) - (a.priority ?? 0) || a.id.localeCompare(b.id));
  for (const spec of candidates) {
    if (nowSec < spec.startsAt || nowSec > spec.endsAt) continue;
    if (!matchesTarget(spec.target, isStar, appVersion)) continue;
    if (!dismissed(spec.id) || spec.dismissible === false) return spec;
    return null;
  }

  if (!fallback) return null;

  let startsAt = fallback.startsAt;
  let endsAt = fallback.endsAt;
  if (livePromo && livePromo.ends_at != null && livePromo.ends_at > nowSec) {
    if (livePromo.ends_at > endsAt) endsAt = livePromo.ends_at;
    if (livePromo.starts_at != null && livePromo.starts_at < startsAt) {
      startsAt = livePromo.starts_at;
    }
  }

  if (nowSec < startsAt || nowSec > endsAt) return null;
  if (dismissed(fallback.id) && fallback.dismissible !== false) return null;
  return endsAt === fallback.endsAt && startsAt === fallback.startsAt
    ? fallback
    : { ...fallback, startsAt, endsAt };
}

function formatClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

function formatCalendarDay(epochSec: number, locale: PromoLocale): string {
  try {
    return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'long' }).format(
      new Date(epochSec * 1000),
    );
  } catch {
    return new Date(epochSec * 1000).toLocaleDateString();
  }
}

export function formatPromoCountdown(endsAtSec: number, nowMs: number, lang: string): string {
  if (!Number.isFinite(endsAtSec) || endsAtSec >= Number.MAX_SAFE_INTEGER) return '';
  const leftMs = endsAtSec * 1000 - nowMs;
  if (leftMs <= 0) return '';
  const locale = resolvePromoLocale(lang);
  const chrome = PROMO_CHROME[locale];
  if (leftMs < DAY_MS) {
    return chrome.left.replace('{time}', formatClock(leftMs));
  }
  return chrome.until.replace('{date}', formatCalendarDay(endsAtSec, locale));
}

export function isPromoDismissed(id: string): boolean {
  try {
    return typeof localStorage !== 'undefined' && localStorage.getItem(DISMISS_PREFIX + id) === '1';
  } catch {
    return false;
  }
}

export function dismissPromo(id: string): void {
  try {
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem(DISMISS_PREFIX + id, '1');
    }
  } catch {
    return;
  }
}
