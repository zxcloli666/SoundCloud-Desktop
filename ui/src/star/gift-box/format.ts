import type { GiftBoxPlanOption, GiftBoxTagOption, PayCurrency } from '../../core/gen/rpc';

export type GiftThemeId = 'newyear' | 'pink_y2k' | 'noir_gold' | 'cyber';

export const GIFT_THEMES: ReadonlyArray<GiftThemeId> = [
  'newyear',
  'pink_y2k',
  'noir_gold',
  'cyber',
];

export type GiftCollectionTab = 'her' | 'him' | 'winter' | 'legendary' | 'all';

export function formatGiftPrice(
  rub: number,
  usdCents: number,
  xtr: number,
  currency: PayCurrency | string,
): string {
  if (currency === 'USD') return `$${(usdCents / 100).toFixed(2)}`;
  if (currency === 'XTR') return `${xtr} ★`;
  return `${rub.toLocaleString('ru-RU')} ₽`;
}

export function calcGiftQuote(
  plan: GiftBoxPlanOption | null,
  tag: GiftBoxTagOption | null,
  comboPct: number,
) {
  const subRub = (plan?.price_rub ?? 0) + (tag?.price_rub ?? 0);
  const subUsd = (plan?.price_usd_cents ?? 0) + (tag?.price_usd_cents ?? 0);
  const subXtr = (plan?.price_xtr ?? 0) + (tag?.price_xtr ?? 0);
  const pct = plan && tag ? comboPct : 0;
  const apply = (v: number) =>
    pct > 0 && v > 0 ? Math.max(1, Math.floor((v * (100 - pct)) / 100)) : v;
  return {
    subRub,
    subUsd,
    subXtr,
    totRub: apply(subRub),
    totUsd: apply(subUsd),
    totXtr: apply(subXtr),
    pct,
  };
}

export function daysToMonths(days: number): number {
  return Math.max(1, Math.round(days / 30));
}
