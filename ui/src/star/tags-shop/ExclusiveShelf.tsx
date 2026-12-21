import { memo, useMemo, useRef } from 'react';
import type { PayMethod, ShopTagSku } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { ChevronDownIcon, ChevronUpIcon, ClockIcon, SparklesIcon } from '../../ui';
import { type CatalogDensity, nearestEndingAt } from './catalogLogic';
import { formatTimeLeft } from './format';
import { SkuTile } from './SkuTile';
import { useGridColumns } from './useFlipRestack';

export const ExclusiveShelf = memo(function ExclusiveShelf({
  skus,
  methods,
  nowMs,
  density,
  expanded,
  folded,
  onToggleExpand,
  onToggleFold,
  onBuy,
  onFocusCases,
}: {
  skus: ReadonlyArray<ShopTagSku>;
  methods: ReadonlyArray<PayMethod>;
  nowMs: number;
  density: CatalogDensity;
  expanded: boolean;
  folded: boolean;
  onToggleExpand: () => void;
  onToggleFold: () => void;
  onBuy: (sku: ShopTagSku) => void;
  onFocusCases: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const bodyRef = useRef<HTMLDivElement | null>(null);
  const minCardWidth = density === 'compact' ? 168 : 205;
  const gridGap = density === 'compact' ? 8 : 10;
  const cols = useGridColumns(bodyRef, minCardWidth, gridGap);

  const soonestEndsAt = useMemo(() => nearestEndingAt(skus), [skus]);
  const soonestLabel = formatTimeLeft(soonestEndsAt, lang, nowMs);

  const hasOverflow = skus.length > cols;
  const isPeek = hasOverflow && !expanded && !folded;
  const hiddenCount = Math.max(0, skus.length - cols);
  const visible = folded ? [] : isPeek ? skus.slice(0, cols) : skus;

  const toggleAction = hasOverflow ? onToggleExpand : onToggleFold;
  const isOpen = hasOverflow ? expanded : !folded;
  const toggleText = hasOverflow
    ? expanded
      ? t('shopExclusivesCollapse')
      : t('shopExclusivesMore').replace('{count}', String(hiddenCount))
    : folded
      ? t('shopExclusivesExpand')
      : t('shopExclusivesCollapse');

  const gridClass = density === 'compact' ? 'ts-sku-grid ts-sku-grid--compact' : 'ts-sku-grid';

  return (
    <div
      className={isPeek ? 'ts-excl ts-excl--peek' : 'ts-excl'}
      data-ui="tag-shop-exclusives"
      data-expanded={isOpen ? 'true' : 'false'}
    >
      <button
        type="button"
        className="ts-excl__head"
        aria-expanded={isOpen}
        data-ui="tag-shop-exclusives-toggle"
        onClick={toggleAction}
      >
        <div className="ts-excl__title-group">
          <span className="ts-excl__icon">
            <SparklesIcon size={13} />
          </span>
          <h3 className="ts-excl__title">{t('shopExclusivesTitle')}</h3>
          <span className="ts-excl__count">{skus.length}</span>
          {soonestLabel && (
            <span className="ts-excl__timer">
              <ClockIcon size={11} />
              <span>{soonestLabel}</span>
            </span>
          )}
        </div>

        <span className="ts-excl__toggle">
          <span>{toggleText}</span>
          {isOpen ? <ChevronUpIcon size={13} /> : <ChevronDownIcon size={13} />}
        </span>
      </button>

      <div ref={bodyRef} className={folded ? 'ts-excl__body is-folded' : 'ts-excl__body'}>
        {!folded && (
          <div className={gridClass}>
            {visible.map((sku) => (
              <SkuTile
                key={sku.id}
                sku={sku}
                methods={methods}
                nowMs={nowMs}
                density={density}
                showExclusiveMark={false}
                onBuy={onBuy}
                onFocusCases={onFocusCases}
              />
            ))}
          </div>
        )}
      </div>
    </div>
  );
});
