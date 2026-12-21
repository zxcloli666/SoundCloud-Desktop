import { useCallback, useEffect, useMemo, useState } from 'react';
import type { PayMethod, ShopTagSku, TagRarity } from '../../core/gen/rpc';
import {
  buildPricePresets,
  type CatalogDensity,
  type CatalogLayout,
  type CatalogPrefs,
  type CatalogSaleFilter,
  type CatalogSort,
  countActiveCustomizations,
  countByRarity,
  DEFAULT_CATALOG_PREFS,
  filterAndSortSkus,
  isExclusiveSku,
  isSoldOutSku,
  loadCatalogPrefs,
  partitionCatalog,
  preferredCurrency,
  SALE_MODES,
  saveCatalogPrefs,
} from './catalogLogic';

export function useCatalogState(
  skus: ReadonlyArray<ShopTagSku>,
  methods: ReadonlyArray<PayMethod>,
  captureFlip: () => void,
) {
  const [prefs, setPrefs] = useState<CatalogPrefs>(() => loadCatalogPrefs());
  const [query, setQuery] = useState('');
  const [exclExpanded, setExclExpanded] = useState(false);
  const [exclFolded, setExclFolded] = useState(false);

  const currency = preferredCurrency(methods);
  const hasCountdown = useMemo(() => skus.some((sku) => sku.ends_at != null), [skus]);

  useEffect(() => {
    saveCatalogPrefs(prefs);
  }, [prefs]);

  const presentModes = useMemo(
    () => SALE_MODES.filter((mode) => skus.some((sku) => sku.sale_mode === mode)),
    [skus],
  );

  const hasBothGroups = useMemo(() => {
    let hasExcl = false;
    let hasReg = false;
    for (const sku of skus) {
      if (isExclusiveSku(sku)) hasExcl = true;
      else hasReg = true;
      if (hasExcl && hasReg) return true;
    }
    return false;
  }, [skus]);

  const hasUnavailable = useMemo(
    () => skus.some((sku) => !sku.owned && (!sku.available || isSoldOutSku(sku))),
    [skus],
  );

  const rarityCounts = useMemo(
    () => countByRarity(skus, prefs, query, currency),
    [skus, prefs, query, currency],
  );

  const pricePresets = useMemo(() => buildPricePresets(skus, currency), [skus, currency]);

  const sortedVisible = useMemo(
    () => filterAndSortSkus(skus, prefs, query, currency),
    [skus, prefs, query, currency],
  );

  const { exclusive, regular } = useMemo(() => partitionCatalog(sortedVisible), [sortedVisible]);

  const activeCount = countActiveCustomizations(prefs, query);
  const exclusiveOnlyFilter = prefs.saleMode === 'rotating' || prefs.saleMode === 'limited';
  const effectiveLayout: CatalogLayout =
    hasBothGroups && !exclusiveOnlyFilter ? prefs.layout : 'split';

  const flipKey = [
    effectiveLayout,
    prefs.sort,
    prefs.rarities.join(','),
    prefs.saleMode,
    prefs.priceMin ?? '',
    prefs.priceMax ?? '',
    prefs.hideOwned ? '1' : '0',
    prefs.onlyAvailable ? '1' : '0',
    prefs.density,
    exclExpanded ? '1' : '0',
    exclFolded ? '1' : '0',
    query,
  ].join('|');

  const updatePrefs = useCallback(
    (updater: (prev: CatalogPrefs) => CatalogPrefs) => {
      captureFlip();
      setPrefs(updater);
    },
    [captureFlip],
  );

  const onLayoutChange = useCallback(
    (layout: CatalogLayout) =>
      updatePrefs((prev) => ({
        ...prev,
        layout,
        saleMode: layout === 'merged' ? 'all' : prev.saleMode,
      })),
    [updatePrefs],
  );

  const onSortChange = useCallback(
    (sort: CatalogSort) => updatePrefs((prev) => ({ ...prev, sort })),
    [updatePrefs],
  );

  const onToggleRarity = useCallback(
    (rarity: TagRarity) =>
      updatePrefs((prev) => ({
        ...prev,
        rarities: prev.rarities.includes(rarity)
          ? prev.rarities.filter((r) => r !== rarity)
          : [...prev.rarities, rarity],
      })),
    [updatePrefs],
  );

  const onSaleModeChange = useCallback(
    (saleMode: CatalogSaleFilter) => {
      captureFlip();
      if (saleMode === 'rotating' || saleMode === 'limited') {
        setExclExpanded(true);
        setExclFolded(false);
      }
      setPrefs((prev) => ({ ...prev, saleMode }));
    },
    [captureFlip],
  );

  const onPriceChange = useCallback(
    (priceMin: number | null, priceMax: number | null) =>
      updatePrefs((prev) => ({ ...prev, priceMin, priceMax })),
    [updatePrefs],
  );

  const onToggleHideOwned = useCallback(
    () => updatePrefs((prev) => ({ ...prev, hideOwned: !prev.hideOwned })),
    [updatePrefs],
  );

  const onToggleOnlyAvailable = useCallback(
    () => updatePrefs((prev) => ({ ...prev, onlyAvailable: !prev.onlyAvailable })),
    [updatePrefs],
  );

  const onToggleDensity = useCallback(
    (density: CatalogDensity) => updatePrefs((prev) => ({ ...prev, density })),
    [updatePrefs],
  );

  const onQueryChange = useCallback(
    (next: string) => {
      captureFlip();
      setQuery(next);
    },
    [captureFlip],
  );

  const onReset = useCallback(() => {
    captureFlip();
    setQuery('');
    setPrefs((prev) => ({
      ...DEFAULT_CATALOG_PREFS,
      layout: prev.layout,
      density: prev.density,
    }));
  }, [captureFlip]);

  const onToggleExclExpand = useCallback(() => {
    captureFlip();
    setExclExpanded((v) => !v);
    setExclFolded(false);
  }, [captureFlip]);

  const onToggleExclFold = useCallback(() => {
    captureFlip();
    setExclFolded((v) => !v);
  }, [captureFlip]);

  return {
    prefs,
    query,
    currency,
    hasCountdown,
    presentModes,
    hasBothGroups,
    hasUnavailable,
    rarityCounts,
    pricePresets,
    sortedVisible,
    exclusive,
    regular,
    activeCount,
    exclusiveOnlyFilter,
    effectiveLayout,
    exclExpanded,
    exclFolded,
    flipKey,
    onLayoutChange,
    onSortChange,
    onToggleRarity,
    onSaleModeChange,
    onPriceChange,
    onToggleHideOwned,
    onToggleOnlyAvailable,
    onToggleDensity,
    onQueryChange,
    onReset,
    onToggleExclExpand,
    onToggleExclFold,
  };
}
