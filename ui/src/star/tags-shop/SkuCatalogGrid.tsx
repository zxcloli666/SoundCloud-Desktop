import { memo, useMemo, useState } from 'react';
import type { PayMethod, ShopTagSku, TagSaleMode } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CheckIcon } from '../../ui';
import { formatCatalogPrice, formatTimeLeft, rarityLabelKey, saleModeLabelKey } from './format';
import { useShopNow } from './useShopNow';
import './tags-shop-catalog.css';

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
  const lang = useLang();
  const [filter, setFilter] = useState<FilterMode>('all');
  const hasCountdown = useMemo(() => skus.some((sku) => sku.ends_at != null), [skus]);
  const nowMs = useShopNow(hasCountdown);

  const presentModes = useMemo(
    () => MODES.filter((mode) => skus.some((sku) => sku.sale_mode === mode)),
    [skus],
  );

  const visible = useMemo(
    () => (filter === 'all' ? skus : skus.filter((sku) => sku.sale_mode === filter)),
    [filter, skus],
  );

  return (
    <section className="ts-block" data-ui="tag-shop-catalog">
      <div className="ts-block__head">
        <h2 className="ts-block__title">{t('shopCatalogTitle')}</h2>
        {presentModes.length > 1 && (
          <div className="ts-seg">
            <button
              type="button"
              className={filter === 'all' ? 'ts-seg__btn is-active' : 'ts-seg__btn'}
              onClick={() => setFilter('all')}
            >
              {t('shopFilterAll')}
            </button>
            {presentModes.map((mode) => (
              <button
                key={mode}
                type="button"
                className={filter === mode ? 'ts-seg__btn is-active' : 'ts-seg__btn'}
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
            const timeLeft = formatTimeLeft(sku.ends_at, lang, nowMs);
            const priceLabel = formatCatalogPrice(sku, methods);
            const soldOut =
              sku.stock_limit != null && sku.remaining_stock != null && sku.remaining_stock <= 0;
            const metaParts: string[] = [];
            if (timeLeft) metaParts.push(timeLeft);
            if (sku.stock_limit != null && sku.remaining_stock != null) {
              metaParts.push(`${sku.remaining_stock}/${sku.stock_limit}`);
            }

            return (
              <article key={sku.id} className={`ts-tile ts-tile--${sku.rarity}`}>
                <div className="ts-tile__top">
                  <span className="ts-rarity-dot">{t(rarityLabelKey(sku.rarity))}</span>
                  {metaParts.length > 0 && (
                    <span className="ts-meta-line">{metaParts.join(' · ')}</span>
                  )}
                </div>

                <div className="ts-tile__stage">
                  <CustomTagPill label={sku.label} gradient={sku.gradient} style={sku.style} />
                </div>

                <div className="ts-tile__foot">
                  {sku.owned ? (
                    <span className="ts-owned">
                      <CheckIcon size={12} />
                      <span>{t('shopOwned')}</span>
                    </span>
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
