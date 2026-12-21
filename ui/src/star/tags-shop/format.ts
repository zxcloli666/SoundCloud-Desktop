import type {
  PayCurrency,
  PayMethod,
  TagCaseKind,
  TagRarity,
  TagSaleMode,
} from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';

export interface ShopPrices {
  price_rub: number;
  price_usd_cents: number;
  price_xtr: number | null;
}

export const RARITY_ORDER: Record<TagRarity, number> = {
  legendary: 0,
  epic: 1,
  rare: 2,
  common: 3,
};

const RESERVED_ROLE_LABELS = new Set([
  'dev',
  'developer',
  'mod',
  'moderator',
  'admin',
  'administrator',
  'founder',
  'staff',
  'owner',
  'разработчик',
  'модератор',
  'администратор',
  'админ',
]);

export function isReservedRoleLabel(raw: string): boolean {
  const normalized = raw
    .trim()
    .toLowerCase()
    .replace(/[\s._-]+/g, '');
  return RESERVED_ROLE_LABELS.has(normalized);
}

export function rarityLabelKey(rarity: TagRarity): MessageKey {
  switch (rarity) {
    case 'legendary':
      return 'shopRarityLegendary';
    case 'epic':
      return 'shopRarityEpic';
    case 'rare':
      return 'shopRarityRare';
    default:
      return 'shopRarityCommon';
  }
}

export function caseKindLabelKey(kind: TagCaseKind): MessageKey {
  switch (kind) {
    case 'seasonal':
      return 'shopKindSeasonal';
    case 'limited':
      return 'shopKindLimited';
    case 'premium':
      return 'shopKindPremium';
    case 'event':
      return 'shopKindEvent';
    default:
      return 'shopKindStandard';
  }
}

export function saleModeLabelKey(mode: TagSaleMode): MessageKey {
  switch (mode) {
    case 'rotating':
      return 'shopFilterRotating';
    case 'limited':
      return 'shopFilterLimited';
    case 'case_only':
      return 'shopFilterCaseOnly';
    default:
      return 'shopFilterPermanent';
  }
}

export function formatChanceBps(bps: number): string {
  const pct = bps / 100;
  if (bps === 0) return '0%';
  if (bps % 100 === 0) return `${pct.toFixed(0)}%`;
  if (bps % 10 === 0) return `${pct.toFixed(1)}%`;
  return `${pct.toFixed(2)}%`;
}

export function formatPriceForCurrency(prices: ShopPrices, currency: PayCurrency): string | null {
  if (currency === 'RUB') {
    return `${prices.price_rub} ₽`;
  }
  if (currency === 'USD') {
    const dollars = prices.price_usd_cents / 100;
    return prices.price_usd_cents % 100 === 0 ? `$${dollars.toFixed(0)}` : `$${dollars.toFixed(2)}`;
  }
  if (prices.price_xtr && prices.price_xtr > 0) {
    return `${prices.price_xtr} XTR`;
  }
  return null;
}

export function formatCatalogPrice(prices: ShopPrices, methods: ReadonlyArray<PayMethod>): string {
  const preferred = methods[0]?.currency ?? 'RUB';
  return (
    formatPriceForCurrency(prices, preferred) ??
    formatPriceForCurrency(prices, 'RUB') ??
    formatPriceForCurrency(prices, 'USD') ??
    ''
  );
}

const TIME_UNITS: Record<string, [string, string, string]> = {
  ru: ['д', 'ч', 'м'],
  uk: ['д', 'г', 'хв'],
  de: ['T', 'Std', 'Min'],
  fr: ['j', 'h', 'min'],
  tr: ['g', 's', 'dk'],
  ko: ['일', '시간', '분'],
  ar: ['ي', 'س', 'د'],
};

export function formatTimeLeft(
  endsAtSec: number | null | undefined,
  lang = 'en',
  nowMs = Date.now(),
): string | null {
  if (!endsAtSec) return null;
  const diff = Math.floor(endsAtSec - nowMs / 1000);
  if (diff <= 0) return null;
  const [d, h, m] = TIME_UNITS[lang] ?? ['d', 'h', 'm'];
  const days = Math.floor(diff / 86400);
  const hours = Math.floor((diff % 86400) / 3600);
  const mins = Math.floor((diff % 3600) / 60);
  if (days > 0) return `${days}${d} ${hours}${h}`;
  if (hours > 0) return `${hours}${h} ${mins}${m}`;
  return `${Math.max(1, mins)}${m}`;
}

export function availableMethodsForPrices(
  methods: ReadonlyArray<PayMethod>,
  prices: ShopPrices,
): PayMethod[] {
  return methods.filter((method) => formatPriceForCurrency(prices, method.currency) !== null);
}
