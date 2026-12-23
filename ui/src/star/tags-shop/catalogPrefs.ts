import type { TagRarity, TagSaleMode } from '../../core/gen/rpc';

export type CatalogSort =
  | 'rarity_desc'
  | 'rarity_asc'
  | 'price_desc'
  | 'price_asc'
  | 'ending_soon'
  | 'name_asc';

export type CatalogLayout = 'split' | 'merged';
export type CatalogDensity = 'normal' | 'compact';
export type CatalogSaleFilter = 'all' | TagSaleMode;

export interface CatalogPrefs {
  layout: CatalogLayout;
  sort: CatalogSort;
  rarities: TagRarity[];
  saleMode: CatalogSaleFilter;
  priceMin: number | null;
  priceMax: number | null;
  hideOwned: boolean;
  onlyAvailable: boolean;
  density: CatalogDensity;
}

export const RARITY_ORDER_LIST: ReadonlyArray<TagRarity> = ['legendary', 'epic', 'rare', 'common'];

export const SALE_MODES: ReadonlyArray<TagSaleMode> = [
  'permanent',
  'rotating',
  'limited',
  'case_only',
];

export const DEFAULT_CATALOG_PREFS: CatalogPrefs = {
  layout: 'split',
  sort: 'rarity_desc',
  rarities: [],
  saleMode: 'all',
  priceMin: null,
  priceMax: null,
  hideOwned: false,
  onlyAvailable: false,
  density: 'normal',
};

const STORAGE_KEY = 'scd.tagShop.catalog.v1';

const VALID_SORTS = new Set<CatalogSort>([
  'rarity_desc',
  'rarity_asc',
  'price_desc',
  'price_asc',
  'ending_soon',
  'name_asc',
]);

const VALID_MODES = new Set<CatalogSaleFilter>([
  'all',
  'permanent',
  'rotating',
  'limited',
  'case_only',
]);

const VALID_RARITIES = new Set<TagRarity>(RARITY_ORDER_LIST);

export function countActiveCustomizations(prefs: CatalogPrefs, query: string): number {
  let count = 0;
  if (prefs.rarities.length > 0) count += prefs.rarities.length;
  if (prefs.saleMode !== 'all') count += 1;
  if (prefs.priceMin != null || prefs.priceMax != null) count += 1;
  if (prefs.hideOwned) count += 1;
  if (prefs.onlyAvailable) count += 1;
  if (prefs.sort !== DEFAULT_CATALOG_PREFS.sort) count += 1;
  if (query.trim().length > 0) count += 1;
  return count;
}

export function loadCatalogPrefs(): CatalogPrefs {
  if (typeof window === 'undefined' || !window.localStorage) return DEFAULT_CATALOG_PREFS;
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return DEFAULT_CATALOG_PREFS;
    const parsed = JSON.parse(raw) as Partial<CatalogPrefs>;
    const rarities = Array.isArray(parsed.rarities)
      ? parsed.rarities.filter((r): r is TagRarity => VALID_RARITIES.has(r as TagRarity))
      : [];
    return {
      layout: parsed.layout === 'merged' ? 'merged' : 'split',
      sort: parsed.sort && VALID_SORTS.has(parsed.sort) ? parsed.sort : 'rarity_desc',
      rarities,
      saleMode: parsed.saleMode && VALID_MODES.has(parsed.saleMode) ? parsed.saleMode : 'all',
      priceMin:
        typeof parsed.priceMin === 'number' && parsed.priceMin >= 0 ? parsed.priceMin : null,
      priceMax:
        typeof parsed.priceMax === 'number' && parsed.priceMax >= 0 ? parsed.priceMax : null,
      hideOwned: Boolean(parsed.hideOwned),
      onlyAvailable: Boolean(parsed.onlyAvailable),
      density: parsed.density === 'compact' ? 'compact' : 'normal',
    };
  } catch {
    return DEFAULT_CATALOG_PREFS;
  }
}

export function saveCatalogPrefs(prefs: CatalogPrefs): void {
  if (typeof window === 'undefined' || !window.localStorage) return;
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs));
  } catch {}
}
