import type { PayCurrency, PayMethod, ShopTagSku, TagRarity } from '../../core/gen/rpc';
import type { CatalogPrefs, CatalogSort } from './catalogPrefs';
import { RARITY_ORDER } from './format';

export * from './catalogPrefs';

export interface PricePreset {
  id: string;
  min: number | null;
  max: number | null;
}

export function isExclusiveSku(sku: ShopTagSku): boolean {
  return sku.sale_mode === 'rotating' || sku.sale_mode === 'limited' || sku.ends_at != null;
}

export function isSoldOutSku(sku: ShopTagSku): boolean {
  return sku.stock_limit != null && sku.remaining_stock != null && sku.remaining_stock <= 0;
}

export function preferredCurrency(methods: ReadonlyArray<PayMethod>): PayCurrency {
  return methods[0]?.currency ?? 'RUB';
}

export function skuPriceAmount(sku: ShopTagSku, currency: PayCurrency): number {
  if (currency === 'USD') return sku.price_usd_cents / 100;
  if (currency === 'XTR' && sku.price_xtr != null && sku.price_xtr > 0) return sku.price_xtr;
  return sku.price_rub;
}

export function formatAmount(amount: number, currency: PayCurrency): string {
  if (currency === 'USD') {
    return Number.isInteger(amount) ? `$${amount}` : `$${amount.toFixed(2)}`;
  }
  if (currency === 'XTR') return `${Math.round(amount)} XTR`;
  return `${Math.round(amount)} ₽`;
}

export function currencySuffix(currency: PayCurrency): string {
  if (currency === 'USD') return '$';
  if (currency === 'XTR') return 'XTR';
  return '₽';
}

export function compareSkus(
  a: ShopTagSku,
  b: ShopTagSku,
  sort: CatalogSort,
  currency: PayCurrency,
): number {
  const rarityDiff = RARITY_ORDER[a.rarity] - RARITY_ORDER[b.rarity];
  const priceA = skuPriceAmount(a, currency);
  const priceB = skuPriceAmount(b, currency);
  const exclDiff = (isExclusiveSku(b) ? 1 : 0) - (isExclusiveSku(a) ? 1 : 0);
  const fallback = a.sort_order - b.sort_order || a.label.localeCompare(b.label);

  switch (sort) {
    case 'rarity_asc':
      return -rarityDiff || priceA - priceB || fallback;
    case 'price_desc':
      return priceB - priceA || rarityDiff || exclDiff || fallback;
    case 'price_asc':
      return priceA - priceB || rarityDiff || exclDiff || fallback;
    case 'ending_soon': {
      const endA = a.ends_at ?? Number.POSITIVE_INFINITY;
      const endB = b.ends_at ?? Number.POSITIVE_INFINITY;
      return endA - endB || rarityDiff || priceB - priceA || fallback;
    }
    case 'name_asc':
      return a.label.localeCompare(b.label) || rarityDiff || fallback;
    default:
      return rarityDiff || priceB - priceA || exclDiff || fallback;
  }
}

export function matchesCatalogBase(
  sku: ShopTagSku,
  prefs: CatalogPrefs,
  query: string,
  currency: PayCurrency,
): boolean {
  if (prefs.saleMode !== 'all' && sku.sale_mode !== prefs.saleMode) return false;
  if (prefs.hideOwned && sku.owned) return false;
  if (prefs.onlyAvailable && (!sku.available || isSoldOutSku(sku))) return false;
  const price = skuPriceAmount(sku, currency);
  if (prefs.priceMin != null && price < prefs.priceMin) return false;
  if (prefs.priceMax != null && price > prefs.priceMax) return false;
  if (query) {
    const q = query.trim().toLowerCase();
    if (q && !sku.label.toLowerCase().includes(q) && !sku.slug.toLowerCase().includes(q)) {
      return false;
    }
  }
  return true;
}

export function filterAndSortSkus(
  skus: ReadonlyArray<ShopTagSku>,
  prefs: CatalogPrefs,
  query: string,
  currency: PayCurrency,
): ShopTagSku[] {
  const raritySet = prefs.rarities.length > 0 ? new Set(prefs.rarities) : null;
  return skus
    .filter((sku) => {
      if (raritySet && !raritySet.has(sku.rarity)) return false;
      return matchesCatalogBase(sku, prefs, query, currency);
    })
    .sort((a, b) => compareSkus(a, b, prefs.sort, currency));
}

export function countByRarity(
  skus: ReadonlyArray<ShopTagSku>,
  prefs: CatalogPrefs,
  query: string,
  currency: PayCurrency,
): Record<TagRarity, number> {
  const counts: Record<TagRarity, number> = {
    legendary: 0,
    epic: 0,
    rare: 0,
    common: 0,
  };
  for (const sku of skus) {
    if (matchesCatalogBase(sku, prefs, query, currency)) {
      counts[sku.rarity] += 1;
    }
  }
  return counts;
}

export function partitionCatalog(skus: ReadonlyArray<ShopTagSku>): {
  exclusive: ShopTagSku[];
  regular: ShopTagSku[];
} {
  const exclusive: ShopTagSku[] = [];
  const regular: ShopTagSku[] = [];
  for (const sku of skus) {
    if (isExclusiveSku(sku)) exclusive.push(sku);
    else regular.push(sku);
  }
  return { exclusive, regular };
}

export function nearestEndingAt(skus: ReadonlyArray<ShopTagSku>): number | null {
  let min: number | null = null;
  for (const sku of skus) {
    if (sku.ends_at != null && (min == null || sku.ends_at < min)) {
      min = sku.ends_at;
    }
  }
  return min;
}

export function buildPricePresets(
  skus: ReadonlyArray<ShopTagSku>,
  currency: PayCurrency,
): PricePreset[] {
  const prices = skus
    .filter((s) => s.sale_mode !== 'case_only')
    .map((s) => skuPriceAmount(s, currency))
    .filter((v) => v > 0);
  if (prices.length < 2) return [];
  const minP = Math.min(...prices);
  const maxP = Math.max(...prices);
  if (maxP <= minP) return [];

  const candidates =
    currency === 'USD'
      ? [1, 2, 5, 10, 20]
      : currency === 'XTR'
        ? [50, 100, 250, 500]
        : [100, 200, 350, 600];

  const caps = candidates.filter((v) => v > minP && v < maxP).slice(0, 3);
  const presets: PricePreset[] = caps.map((cap) => ({
    id: `max-${cap}`,
    min: null,
    max: cap,
  }));
  const topAnchor = caps[caps.length - 1];
  if (topAnchor != null) {
    presets.push({ id: `min-${topAnchor}`, min: topAnchor, max: null });
  }
  return presets;
}
