import { memo, useCallback, useRef } from 'react';
import type { PayMethod, ShopTagSku } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CatalogControls } from './CatalogControls';
import { ExclusiveShelf } from './ExclusiveShelf';
import { SkuTile } from './SkuTile';
import { useCatalogState } from './useCatalogState';
import { useFlipRestack } from './useFlipRestack';
import { useShopNow } from './useShopNow';
import './tags-shop-catalog.css';
import './tags-shop-controls.css';
import './tags-shop-shelves.css';

export const SkuCatalogGrid = memo(function SkuCatalogGrid({
  skus,
  methods,
  onBuy,
  onFocusCases,
}: {
  skus: ReadonlyArray<ShopTagSku>;
  methods: ReadonlyArray<PayMethod>;
  onBuy: (sku: ShopTagSku) => void;
  onFocusCases: () => void;
}) {
  const t = useT();
  const stageRef = useRef<HTMLDivElement | null>(null);
  const captureRef = useRef<() => void>(() => {});
  const capture = useCallback(() => captureRef.current(), []);
  const state = useCatalogState(skus, methods, capture);
  captureRef.current = useFlipRestack(stageRef, state.flipKey);
  const nowMs = useShopNow(state.hasCountdown);

  const gridClass =
    state.prefs.density === 'compact' ? 'ts-sku-grid ts-sku-grid--compact' : 'ts-sku-grid';

  return (
    <section className="ts-block" data-ui="tag-shop-catalog">
      <CatalogControls
        prefs={state.prefs}
        query={state.query}
        currency={state.currency}
        totalCount={skus.length}
        visibleCount={state.sortedVisible.length}
        hasBothGroups={state.hasBothGroups}
        hasTimed={state.hasCountdown}
        hasUnavailable={state.hasUnavailable}
        presentModes={state.presentModes}
        rarityCounts={state.rarityCounts}
        pricePresets={state.pricePresets}
        activeCount={state.activeCount}
        onLayoutChange={state.onLayoutChange}
        onSortChange={state.onSortChange}
        onToggleRarity={state.onToggleRarity}
        onSaleModeChange={state.onSaleModeChange}
        onPriceChange={state.onPriceChange}
        onToggleHideOwned={state.onToggleHideOwned}
        onToggleOnlyAvailable={state.onToggleOnlyAvailable}
        onToggleDensity={state.onToggleDensity}
        onQueryChange={state.onQueryChange}
        onReset={state.onReset}
      />

      <div ref={stageRef} className="ts-cat-stage" data-layout={state.effectiveLayout}>
        {skus.length === 0 ? (
          <div className="ts-empty-note">{t('shopEmptyCatalog')}</div>
        ) : state.sortedVisible.length === 0 ? (
          <div className="ts-empty-filter">
            <span>{t('shopNoMatches')}</span>
            <button type="button" className="ts-btn ts-btn--ghost" onClick={state.onReset}>
              {t('shopFilterReset')}
            </button>
          </div>
        ) : state.effectiveLayout === 'merged' ? (
          <div className={gridClass} data-ui="tag-shop-merged-grid">
            {state.sortedVisible.map((sku) => (
              <SkuTile
                key={sku.id}
                sku={sku}
                methods={methods}
                nowMs={nowMs}
                density={state.prefs.density}
                showExclusiveMark
                onBuy={onBuy}
                onFocusCases={onFocusCases}
              />
            ))}
          </div>
        ) : (
          <>
            {state.exclusive.length > 0 && (
              <ExclusiveShelf
                skus={state.exclusive}
                methods={methods}
                nowMs={nowMs}
                density={state.prefs.density}
                expanded={state.exclExpanded || state.exclusiveOnlyFilter}
                folded={state.exclFolded && !state.exclusiveOnlyFilter}
                onToggleExpand={state.onToggleExclExpand}
                onToggleFold={state.onToggleExclFold}
                onBuy={onBuy}
                onFocusCases={onFocusCases}
              />
            )}

            {state.regular.length > 0 && (
              <div className="ts-main-shelf" data-ui="tag-shop-regular-shelf">
                {state.exclusive.length > 0 && (
                  <div className="ts-main-shelf__head">
                    <span className="ts-main-shelf__title">{t('shopFilterPermanent')}</span>
                    <span className="ts-block__badge">{state.regular.length}</span>
                  </div>
                )}
                <div className={gridClass}>
                  {state.regular.map((sku) => (
                    <SkuTile
                      key={sku.id}
                      sku={sku}
                      methods={methods}
                      nowMs={nowMs}
                      density={state.prefs.density}
                      showExclusiveMark={false}
                      onBuy={onBuy}
                      onFocusCases={onFocusCases}
                    />
                  ))}
                </div>
              </div>
            )}
          </>
        )}
      </div>
    </section>
  );
});
