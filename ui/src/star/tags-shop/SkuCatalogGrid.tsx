import { memo, useMemo, useState } from 'react';
import type { PayMethod, ShopTagSku, TagSaleMode } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { formatCatalogPrice, formatTimeLeft, rarityLabelKey, saleModeLabelKey } from './format';

type FilterMode = 'all' | TagSaleMode;

const MODES: ReadonlyArray<TagSaleMode> = ['permanent', 'rotating', 'limited', 'case_only'];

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
  const [filter, setFilter] = useState<FilterMode>('all');

  const presentModes = useMemo(
    () => MODES.filter((mode) => skus.some((sku) => sku.sale_mode === mode)),
    [skus],
  );

  const visible = useMemo(
    () => (filter === 'all' ? skus : skus.filter((sku) => sku.sale_mode === filter)),
    [filter, skus],
  );

  return (
    <section className="ts-section" data-ui="tag-shop-catalog">
      <div className="ts-section__head">
        <h2 className="ts-section__title">{t('shopCatalogTitle')}</h2>
        {presentModes.length > 1 && (
          <div className="ts-filter-row">
            <button
              type="button"
              className={filter === 'all' ? 'ts-chip-btn is-active' : 'ts-chip-btn'}
              onClick={() => setFilter('all')}
            >
              {t('shopFilterAll')}
            </button>
            {presentModes.map((mode) => (
              <button
                key={mode}
                type="button"
                className={filter === mode ? 'ts-chip-btn is-active' : 'ts-chip-btn'}
                onClick={() => setFilter(mode)}
              >
                {t(saleModeLabelKey(mode))}
              </button>
            ))}
          </div>
        )}
      </div>

      {visible.length === 0 ? (
        <div className="ts-empty-note">{t('shopEmptyCatalog')}</div>
      ) : (
        <div className="ts-sku-grid">
          {visible.map((sku) => {
            const timeLeft = formatTimeLeft(sku.ends_at);
            const priceLabel = formatCatalogPrice(sku, methods);
            const soldOut =
              sku.stock_limit != null && sku.remaining_stock != null && sku.remaining_stock <= 0;

            return (
              <article
                key={sku.id}
                className={`ts-sku-card ts-sku-card--${sku.rarity}${sku.owned ? ' is-owned' : ''}`}
              >
                <div className="ts-sku-card__top">
                  <span className={`ts-rarity ts-rarity--${sku.rarity}`}>
                    {t(rarityLabelKey(sku.rarity))}
                  </span>
                  {sku.sale_mode !== 'permanent' && (
                    <span className="ts-mode-chip">{t(saleModeLabelKey(sku.sale_mode))}</span>
                  )}
                </div>

                <div className="ts-sku-card__stage">
                  <CustomTagPill label={sku.label} gradient={sku.gradient} style={sku.style} />
                </div>

                {sku.description && <p className="ts-sku-card__desc">{sku.description}</p>}

                {(timeLeft || sku.stock_limit != null) && (
                  <div className="ts-sku-card__meta">
                    {timeLeft && <span>{t('shopEndsIn').replace('{time}', timeLeft)}</span>}
                    {sku.stock_limit != null && sku.remaining_stock != null && (
                      <span>
                        {t('shopStockLeft')
                          .replace('{left}', String(sku.remaining_stock))
                          .replace('{total}', String(sku.stock_limit))}
                      </span>
                    )}
                  </div>
                )}

                <div className="ts-sku-card__foot">
                  {sku.owned ? (
                    <span className="ts-owned-pill">{t('shopOwned')}</span>
                  ) : sku.sale_mode === 'case_only' ? (
                    <button
                      type="button"
                      className="ts-btn ts-btn--ghost ts-btn--full"
                      onClick={onFocusCases}
                    >
                      {t('shopCaseOnlyBtn')}
                    </button>
                  ) : (
                    <>
                      <span className="ts-price">{priceLabel}</span>
                      <button
                        type="button"
                        className="ts-btn ts-btn--primary"
                        disabled={!sku.available || soldOut}
                        onClick={() => onBuy(sku)}
                      >
                        {soldOut
                          ? t('shopSoldOut')
                          : sku.available
                            ? t('shopBuy')
                            : t('shopUnavailable')}
                      </button>
                    </>
                  )}
                </div>
              </article>
            );
          })}
        </div>
      )}
    </section>
  );
});
