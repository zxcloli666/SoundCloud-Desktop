import { memo, useMemo } from 'react';
import type { PayMethod, ShopTagCase, ShopTagCaseItem, TagRarity } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CrownIcon, SparklesIcon } from '../../ui';
import { formatCatalogPrice, formatTimeLeft, RARITY_ORDER } from './format';
import { useShopNow } from './useShopNow';
import './tags-shop-catalog.css';

function previewRank(item: ShopTagCaseItem): number {
  if (item.reward_kind === 'custom_tag_slot') return -1;
  return RARITY_ORDER[(item.rarity ?? 'common') as TagRarity];
}

function selectPreviewItems(items: ReadonlyArray<ShopTagCaseItem>): ShopTagCaseItem[] {
  return [...items]
    .sort(
      (a, b) =>
        previewRank(a) - previewRank(b) ||
        a.effective_chance_bps - b.effective_chance_bps ||
        a.weight - b.weight,
    )
    .slice(0, 4);
}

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
  const lang = useLang();
  const hasCountdown = useMemo(() => cases.some((c) => c.ends_at != null), [cases]);
  const nowMs = useShopNow(hasCountdown);
  if (cases.length === 0) return null;

  return (
    <section className="ts-block" data-ui="tag-shop-cases">
      <div className="ts-block__head">
        <div className="ts-block__left">
          <h2 className="ts-block__title">
            <SparklesIcon size={15} />
            <span>{t('shopCasesTitle')}</span>
          </h2>
          <span className="ts-block__badge">{t('shopCasesHint')}</span>
        </div>
      </div>

      <div className="ts-crate-grid">
        {cases.map((tagCase) => {
          const timeLeft = formatTimeLeft(tagCase.ends_at, lang, nowMs);
          const priceLabel = formatCatalogPrice(tagCase, methods);
          const previewItems = selectPreviewItems(tagCase.items);
          const metaParts: string[] = [];
          if (timeLeft) metaParts.push(timeLeft);
          if (tagCase.stock_limit != null && tagCase.remaining_stock != null) {
            metaParts.push(`${tagCase.remaining_stock}/${tagCase.stock_limit}`);
          }

          return (
            <article
              key={tagCase.id}
              className={`ts-crate ts-crate--${tagCase.kind}`}
              onClick={() => onSelect(tagCase)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  onSelect(tagCase);
                }
              }}
            >
              <div className="ts-crate__top">
                <h3 className="ts-crate__title">{tagCase.name}</h3>
                {tagCase.unowned_count === 0 ? (
                  <span className="ts-chip ts-chip--ok">{t('shopCaseCompleted')}</span>
                ) : (
                  <span className="ts-chip">
                    {t('shopCaseRemaining').replace('{count}', String(tagCase.unowned_count))}
                  </span>
                )}
              </div>

              <div className="ts-crate__stage">
                {previewItems.map((item) =>
                  item.reward_kind === 'custom_tag_slot' ? (
                    <span key={item.id} className="ts-jackpot">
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

              <div className="ts-crate__foot">
                <div className="ts-crate__price-col">
                  <span className="ts-price">{priceLabel}</span>
                  {(tagCase.star_bonus_days ?? 0) > 0 && (
                    <span className="ts-star-bonus">
                      {t('shopStarBonus').replace('{days}', String(tagCase.star_bonus_days))}
                    </span>
                  )}
                  {metaParts.length > 0 && (
                    <span className="ts-meta-line">{metaParts.join(' · ')}</span>
                  )}
                </div>
                <button
                  type="button"
                  className="ts-btn ts-btn--primary"
                  onClick={(e) => {
                    e.stopPropagation();
                    onSelect(tagCase);
                  }}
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
