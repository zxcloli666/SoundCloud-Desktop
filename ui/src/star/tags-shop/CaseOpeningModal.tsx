import { memo, useMemo, useState } from 'react';
import type {
  PayMethod,
  ShopCaseOpeningView,
  ShopOrderView,
  ShopTagCase,
  TagRarity,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CloseIcon, CrownIcon, SparklesIcon } from '../../ui';
import {
  caseKindLabelKey,
  formatCatalogPrice,
  formatChanceBps,
  RARITY_ORDER,
  rarityLabelKey,
} from './format';
import { ShopCheckoutModal } from './ShopCheckoutModal';

export const CaseOpeningModal = memo(function CaseOpeningModal({
  tagCase,
  methods,
  onClose,
  onOpened,
}: {
  tagCase: ShopTagCase;
  methods: ReadonlyArray<PayMethod>;
  onClose: () => void;
  onOpened: (order: ShopOrderView) => void;
}) {
  const t = useT();
  const [paying, setPaying] = useState(false);
  const [drop, setDrop] = useState<ShopCaseOpeningView | null>(null);

  const sortedItems = useMemo(() => {
    return [...tagCase.items].sort((a, b) => {
      const ra = RARITY_ORDER[(a.rarity ?? 'legendary') as TagRarity];
      const rb = RARITY_ORDER[(b.rarity ?? 'legendary') as TagRarity];
      if (ra !== rb) return ra - rb;
      return b.effective_chance_bps - a.effective_chance_bps;
    });
  }, [tagCase.items]);

  const priceLabel = formatCatalogPrice(tagCase, methods);
  const canBuy = tagCase.available && tagCase.unowned_count > 0;

  if (paying) {
    return (
      <ShopCheckoutModal
        title={tagCase.name}
        productKind="tag_case"
        productRef={tagCase.slug}
        prices={tagCase}
        methods={methods}
        onClose={() => setPaying(false)}
        onGranted={(order) => {
          setPaying(false);
          onOpened(order);
          if (order.shopResult?.opening) {
            setDrop(order.shopResult.opening);
          } else {
            onClose();
          }
        }}
      />
    );
  }

  return (
    <div
      className="ts-modal-backdrop"
      role="dialog"
      aria-modal="true"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="ts-modal ts-modal--wide" data-ui="tag-shop-case-modal">
        <div className="ts-modal__head">
          <div className="ts-modal__title-group">
            <span className={`ts-kind-badge ts-kind-badge--${tagCase.kind}`}>
              {t(caseKindLabelKey(tagCase.kind))}
            </span>
            <h3 className="ts-modal__title">{tagCase.name}</h3>
          </div>
          <button
            type="button"
            className="ts-icon-btn"
            aria-label={t('shopClose')}
            onClick={onClose}
          >
            <CloseIcon size={16} />
          </button>
        </div>

        {drop ? (
          <div className={`ts-drop-stage ts-drop-stage--${drop.rolled_rarity ?? 'legendary'}`}>
            <div className="ts-drop-stage__eyebrow">{t('shopCaseDropTitle')}</div>
            <div className="ts-drop-stage__reward">
              {drop.reward_kind === 'custom_tag_slot' ? (
                <div className="ts-jackpot-pill">
                  <CrownIcon size={16} />
                  <span>{t('shopCaseJackpotLabel')}</span>
                </div>
              ) : (
                <CustomTagPill
                  label={drop.rolled_label ?? ''}
                  gradient={drop.rolled_gradient}
                  style={drop.rolled_style}
                />
              )}
            </div>
            {drop.rolled_rarity && (
              <span className={`ts-rarity ts-rarity--${drop.rolled_rarity}`}>
                {t(rarityLabelKey(drop.rolled_rarity))}
              </span>
            )}
            {drop.effective_chance_bps != null && (
              <div className="ts-drop-stage__chance">
                {t('shopCaseDropChance').replace(
                  '{pct}',
                  formatChanceBps(drop.effective_chance_bps),
                )}
              </div>
            )}
            <div className="ts-drop-stage__note">
              {drop.reward_kind === 'custom_tag_slot'
                ? t('shopCaseJackpotReady')
                : t('shopPurchaseDone')}
            </div>
            <button type="button" className="ts-btn ts-btn--primary" onClick={onClose}>
              {t('shopClose')}
            </button>
          </div>
        ) : (
          <>
            {tagCase.description && <p className="ts-modal__desc">{tagCase.description}</p>}
            <div className="ts-case-meta-row">
              <span>{t('shopCasesHint')}</span>
              {tagCase.unowned_count > 0 ? (
                <span className="ts-chip">
                  {t('shopCaseRemaining').replace('{count}', String(tagCase.unowned_count))}
                </span>
              ) : (
                <span className="ts-chip ts-chip--ok">{t('shopCaseCompleted')}</span>
              )}
            </div>

            <div className="ts-field-label">{t('shopCasePoolTitle')}</div>
            <div className="ts-pool-list">
              {sortedItems.map((item) => {
                const rarity = (item.rarity ?? 'legendary') as TagRarity;
                return (
                  <div
                    key={item.id}
                    className={item.owned ? 'ts-pool-row is-owned' : 'ts-pool-row'}
                  >
                    <div className="ts-pool-row__left">
                      {item.reward_kind === 'custom_tag_slot' ? (
                        <span className="ts-jackpot-pill is-small">
                          <CrownIcon size={12} />
                          <span>{t('shopCaseJackpotLabel')}</span>
                        </span>
                      ) : (
                        <CustomTagPill
                          label={item.label ?? ''}
                          gradient={item.gradient}
                          style={item.style}
                        />
                      )}
                      <span className={`ts-rarity ts-rarity--${rarity}`}>
                        {t(rarityLabelKey(rarity))}
                      </span>
                    </div>
                    <div className="ts-pool-row__right">
                      {item.owned ? (
                        <span className="ts-owned-pill">{t('shopOwned')}</span>
                      ) : (
                        <span className="ts-chance-pill">
                          {formatChanceBps(item.effective_chance_bps)}
                        </span>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>

            <div className="ts-modal__foot">
              <button type="button" className="ts-btn ts-btn--ghost" onClick={onClose}>
                {t('shopClose')}
              </button>
              <button
                type="button"
                className="ts-btn ts-btn--primary"
                disabled={!canBuy}
                onClick={() => setPaying(true)}
              >
                <SparklesIcon size={14} />
                <span>
                  {tagCase.unowned_count === 0
                    ? t('shopCaseCompleted')
                    : !tagCase.available
                      ? t('shopUnavailable')
                      : `${t('shopOpenCase')} · ${priceLabel}`}
                </span>
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
});
