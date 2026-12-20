import { memo } from 'react';
import type { PayMethod, ShopTagCase } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CrownIcon, SparklesIcon } from '../../ui';
import { caseKindLabelKey, formatCatalogPrice, formatTimeLeft } from './format';

export const CaseGrid = memo(function CaseGrid({
  cases,
  methods,
  onSelect,
}: {
  cases: ReadonlyArray<ShopTagCase>;
  methods: ReadonlyArray<PayMethod>;
  onSelect: (tagCase: ShopTagCase) => void;
}) {
  const t = useT();
  if (cases.length === 0) return null;

  return (
    <section className="ts-section" data-ui="tag-shop-cases">
      <div className="ts-section__head">
        <div>
          <h2 className="ts-section__title">
            <SparklesIcon size={16} />
            <span>{t('shopCasesTitle')}</span>
          </h2>
          <p className="ts-section__hint">{t('shopCasesHint')}</p>
        </div>
      </div>

      <div className="ts-case-grid">
        {cases.map((tagCase) => {
          const timeLeft = formatTimeLeft(tagCase.ends_at);
          const priceLabel = formatCatalogPrice(tagCase, methods);
          const previewItems = tagCase.items.slice(0, 4);

          return (
            <article key={tagCase.id} className={`ts-case-card ts-case-card--${tagCase.kind}`}>
              <div className="ts-case-card__top">
                <span className={`ts-kind-badge ts-kind-badge--${tagCase.kind}`}>
                  {t(caseKindLabelKey(tagCase.kind))}
                </span>
                {tagCase.unowned_count === 0 ? (
                  <span className="ts-chip ts-chip--ok">{t('shopCaseCompleted')}</span>
                ) : (
                  <span className="ts-chip">
                    {t('shopCaseRemaining').replace('{count}', String(tagCase.unowned_count))}
                  </span>
                )}
              </div>

              <h3 className="ts-case-card__title">{tagCase.name}</h3>
              {tagCase.description && <p className="ts-case-card__desc">{tagCase.description}</p>}

              <div className="ts-case-card__pills">
                {previewItems.map((item) =>
                  item.reward_kind === 'custom_tag_slot' ? (
                    <span key={item.id} className="ts-jackpot-pill is-small">
                      <CrownIcon size={10} />
                      <span>{t('shopCaseJackpotLabel')}</span>
                    </span>
                  ) : (
                    <CustomTagPill
                      key={item.id}
                      label={item.label ?? ''}
                      gradient={item.gradient}
                      style={item.style}
                      compact
                    />
                  ),
                )}
              </div>

              {(timeLeft || tagCase.stock_limit != null) && (
                <div className="ts-sku-card__meta">
                  {timeLeft && <span>{t('shopEndsIn').replace('{time}', timeLeft)}</span>}
                  {tagCase.stock_limit != null && tagCase.remaining_stock != null && (
                    <span>
                      {t('shopStockLeft')
                        .replace('{left}', String(tagCase.remaining_stock))
                        .replace('{total}', String(tagCase.stock_limit))}
                    </span>
                  )}
                </div>
              )}

              <div className="ts-case-card__foot">
                <span className="ts-price">{priceLabel}</span>
                <button
                  type="button"
                  className="ts-btn ts-btn--primary"
                  onClick={() => onSelect(tagCase)}
                >
                  {t('shopOpenCase')}
                </button>
              </div>
            </article>
          );
        })}
      </div>
    </section>
  );
});
