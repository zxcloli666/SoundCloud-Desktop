import type { PayPromo } from '../core/gen/rpc';
import { PROMO_CHROME } from './copy';
import { NY_2027_STAR_BOX_PROMO } from './presets';
import {
  PROMO_LOCALES,
  type PromoCopy,
  type PromoLocale,
  type PromoLocaleMap,
  type PromoShowcaseSpec,
} from './types';

export { parseRemoteShowcase } from './remote';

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

export function resolveActiveShowcase(input: {
  nowSec: number;
  remoteSpec?: PromoShowcaseSpec | null;
  livePromo?: PayPromo | null;
  fallback?: PromoShowcaseSpec | null;
  isDismissed?: (id: string) => boolean;
}): PromoShowcaseSpec | null {
  const { nowSec, remoteSpec, livePromo, fallback = NY_2027_STAR_BOX_PROMO, isDismissed } = input;
  const dismissed = (id: string) => (isDismissed ? isDismissed(id) : false);

  if (remoteSpec && nowSec >= remoteSpec.startsAt && nowSec <= remoteSpec.endsAt) {
    if (!dismissed(remoteSpec.id) || remoteSpec.dismissible === false) {
      return remoteSpec;
    }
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
