import { memo, useRef, useState } from 'react';
import type { PayCurrency, TagRarity, TagSaleMode } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import {
  ArrowUpDownIcon,
  ChevronDownIcon,
  Chip,
  CloseIcon,
  LayoutGridIcon,
  Menu,
  MenuItem,
  RotateCcwIcon,
  SearchIcon,
} from '../../ui';
import type {
  CatalogDensity,
  CatalogLayout,
  CatalogPrefs,
  CatalogSaleFilter,
  CatalogSort,
  PricePreset,
} from './catalogLogic';
import { saleModeLabelKey } from './format';
import { PriceFilterMenu } from './PriceFilterMenu';
import { RarityFilterPills } from './RarityFilterPills';

const SORT_LABELS: Record<CatalogSort, MessageKey> = {
  rarity_desc: 'shopSortRarityDesc',
  rarity_asc: 'shopSortRarityAsc',
  price_desc: 'shopSortPriceDesc',
  price_asc: 'shopSortPriceAsc',
  ending_soon: 'shopSortEndingSoon',
  name_asc: 'shopSortNameAsc',
};

const ALL_SORTS: ReadonlyArray<CatalogSort> = [
  'rarity_desc',
  'rarity_asc',
  'price_desc',
  'price_asc',
  'ending_soon',
  'name_asc',
];

export const CatalogControls = memo(function CatalogControls({
  prefs,
  query,
  currency,
  totalCount,
  visibleCount,
  hasBothGroups,
  hasTimed,
  hasUnavailable,
  presentModes,
  rarityCounts,
  pricePresets,
  activeCount,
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
}: {
  prefs: CatalogPrefs;
  query: string;
  currency: PayCurrency;
  totalCount: number;
  visibleCount: number;
  hasBothGroups: boolean;
  hasTimed: boolean;
  hasUnavailable: boolean;
  presentModes: ReadonlyArray<TagSaleMode>;
  rarityCounts: Record<TagRarity, number>;
  pricePresets: ReadonlyArray<PricePreset>;
  activeCount: number;
  onLayoutChange: (layout: CatalogLayout) => void;
  onSortChange: (sort: CatalogSort) => void;
  onToggleRarity: (rarity: TagRarity) => void;
  onSaleModeChange: (mode: CatalogSaleFilter) => void;
  onPriceChange: (min: number | null, max: number | null) => void;
  onToggleHideOwned: () => void;
  onToggleOnlyAvailable: () => void;
  onToggleDensity: (density: CatalogDensity) => void;
  onQueryChange: (value: string) => void;
  onReset: () => void;
}) {
  const t = useT();
  const [sortOpen, setSortOpen] = useState(false);
  const [typeOpen, setTypeOpen] = useState(false);
  const sortBtnRef = useRef<HTMLButtonElement | null>(null);
  const typeBtnRef = useRef<HTMLButtonElement | null>(null);

  const sortOptions = hasTimed ? ALL_SORTS : ALL_SORTS.filter((s) => s !== 'ending_soon');
  const typeChipLabel =
    prefs.saleMode === 'all' ? t('shopFilterType') : t(saleModeLabelKey(prefs.saleMode));
  const countText =
    visibleCount === totalCount ? String(totalCount) : `${visibleCount} / ${totalCount}`;

  return (
    <div className="ts-cat-controls">
      <div className="ts-cat-head">
        <div className="ts-block__left">
          <h2 className="ts-block__title">{t('shopCatalogTitle')}</h2>
          <span className="ts-block__badge">{countText}</span>
        </div>

        <div className="ts-cat-actions">
          {hasBothGroups && (
            <div className="ts-seg" data-ui="tag-shop-layout-switch">
              <button
                type="button"
                className={prefs.layout === 'split' ? 'ts-seg__btn is-active' : 'ts-seg__btn'}
                onClick={() => onLayoutChange('split')}
              >
                {t('shopLayoutSplit')}
              </button>
              <button
                type="button"
                className={prefs.layout === 'merged' ? 'ts-seg__btn is-active' : 'ts-seg__btn'}
                onClick={() => onLayoutChange('merged')}
              >
                {t('shopLayoutMerged')}
              </button>
            </div>
          )}

          <Chip
            ref={sortBtnRef}
            className="ts-ctrl-chip"
            icon={<ArrowUpDownIcon size={12} />}
            label={t(SORT_LABELS[prefs.sort])}
            trailing={<ChevronDownIcon size={11} />}
            active={prefs.sort !== 'rarity_desc'}
            dataUi="tag-shop-sort"
            onClick={() => setSortOpen((v) => !v)}
          />
          <Menu
            open={sortOpen}
            anchorRef={sortBtnRef}
            align="end"
            width={210}
            ariaLabel={t(SORT_LABELS[prefs.sort])}
            onClose={() => setSortOpen(false)}
          >
            {sortOptions.map((option) => (
              <MenuItem
                key={option}
                label={t(SORT_LABELS[option])}
                active={prefs.sort === option}
                onClick={() => {
                  onSortChange(option);
                  setSortOpen(false);
                }}
              />
            ))}
          </Menu>

          <button
            type="button"
            className={
              prefs.density === 'compact' ? 'ts-icon-btn ts-icon-btn--active' : 'ts-icon-btn'
            }
            aria-pressed={prefs.density === 'compact'}
            aria-label={t('shopDensityCompact')}
            title={t('shopDensityCompact')}
            onClick={() => onToggleDensity(prefs.density === 'compact' ? 'normal' : 'compact')}
          >
            <LayoutGridIcon size={13} />
          </button>
        </div>
      </div>

      <div className="ts-cat-bar">
        <RarityFilterPills
          selected={prefs.rarities}
          counts={rarityCounts}
          onToggle={onToggleRarity}
        />

        <div className="ts-filter-group">
          {presentModes.length > 1 && (
            <>
              <Chip
                ref={typeBtnRef}
                className="ts-ctrl-chip"
                label={typeChipLabel}
                trailing={<ChevronDownIcon size={11} />}
                active={prefs.saleMode !== 'all'}
                dataUi="tag-shop-type-filter"
                onClick={() => setTypeOpen((v) => !v)}
              />
              <Menu
                open={typeOpen}
                anchorRef={typeBtnRef}
                align="start"
                width={184}
                ariaLabel={t('shopFilterType')}
                onClose={() => setTypeOpen(false)}
              >
                <MenuItem
                  label={t('shopFilterAll')}
                  active={prefs.saleMode === 'all'}
                  onClick={() => {
                    onSaleModeChange('all');
                    setTypeOpen(false);
                  }}
                />
                {presentModes.map((mode) => (
                  <MenuItem
                    key={mode}
                    label={t(saleModeLabelKey(mode))}
                    active={prefs.saleMode === mode}
                    onClick={() => {
                      onSaleModeChange(mode);
                      setTypeOpen(false);
                    }}
                  />
                ))}
              </Menu>
            </>
          )}

          <PriceFilterMenu
            currency={currency}
            priceMin={prefs.priceMin}
            priceMax={prefs.priceMax}
            presets={pricePresets}
            onChange={onPriceChange}
          />

          <Chip
            toggle
            className="ts-ctrl-chip"
            label={t('shopFilterHideOwned')}
            active={prefs.hideOwned}
            dataUi="tag-shop-hide-owned"
            onClick={onToggleHideOwned}
          />

          {hasUnavailable && (
            <Chip
              toggle
              className="ts-ctrl-chip"
              label={t('shopFilterInStock')}
              active={prefs.onlyAvailable}
              dataUi="tag-shop-in-stock"
              onClick={onToggleOnlyAvailable}
            />
          )}

          <div className="ts-search">
            <SearchIcon size={12} />
            <input
              type="text"
              value={query}
              placeholder={t('shopSearchPh')}
              aria-label={t('shopSearchPh')}
              onChange={(e) => onQueryChange(e.target.value)}
            />
            {query && (
              <button
                type="button"
                className="ts-search__clear"
                aria-label={t('shopFilterReset')}
                onClick={() => onQueryChange('')}
              >
                <CloseIcon size={11} />
              </button>
            )}
          </div>

          {activeCount > 0 && (
            <button
              type="button"
              className="ts-reset-btn"
              title={t('shopFilterReset')}
              data-ui="tag-shop-reset-filters"
              onClick={onReset}
            >
              <RotateCcwIcon size={12} />
              <span>{t('shopFilterReset')}</span>
            </button>
          )}
        </div>
      </div>
    </div>
  );
});
