import { memo, useMemo, useState } from 'react';
import type {
  PayMethod,
  PayOrderSummary,
  ShopCaseOpeningView,
  ShopTagCase,
  TagRarity,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CheckIcon, CloseIcon, CrownIcon, SparklesIcon } from '../../ui';
import { formatCatalogPrice, RARITY_ORDER, rarityLabelKey } from './format';
import { ShopCheckoutModal } from './ShopCheckoutModal';
import { CheckoutPerksList, isDiscordRoleRarity, StarBonusPill } from './TagPerksBadges';
import './tags-shop-modal.css';

export const CaseOpeningModal = memo(function CaseOpeningModal({
  tagCase,
  methods,
  onClose,
  onOpened,
}: {
  tagCase: ShopTagCase;
  methods: ReadonlyArray<PayMethod>;
  onClose: () => void;
  onOpened: (order: PayOrderSummary) => void;
}) {
  const t = useT();
  const [paying, setPaying] = useState(false);
  const [drop, setDrop] = useState<ShopCaseOpeningView | null>(null);
  const [bonusDays, setBonusDays] = useState(0);

  const { jackpotItem, tagItems } = useMemo(() => {
    const jackpot = tagCase.items.find((item) => item.reward_kind === 'custom_tag_slot') ?? null;
    const rest = tagCase.items
      .filter((item) => item.reward_kind !== 'custom_tag_slot')
      .sort((a, b) => {
        const ra = RARITY_ORDER[(a.rarity ?? 'common') as TagRarity];
        const rb = RARITY_ORDER[(b.rarity ?? 'common') as TagRarity];
        return ra - rb || a.effective_chance_bps - b.effective_chance_bps || a.weight - b.weight;
      });
    return { jackpotItem: jackpot, tagItems: rest };
  }, [tagCase.items]);

  const priceLabel = formatCatalogPrice(tagCase, methods);
  const canBuy = tagCase.available && tagCase.unowned_count > 0;

  if (paying) {
    const previewTags = tagItems.filter((item) => !item.owned).slice(0, 3);
    const showcase = (previewTags.length > 0 ? previewTags : tagItems.slice(0, 3)).map((item) => (
      <CustomTagPill
        key={item.id}
        label={item.label ?? ''}
        gradient={item.gradient}
        style={item.style}
        compact
      />
    ));
    const caseBonus = tagCase.star_bonus_days ?? 0;
    const hasDiscordDrop =
      jackpotItem !== null ||
      tagItems.some((item) => !item.owned && isDiscordRoleRarity(item.rarity));
    const checkoutSub =
      caseBonus > 0
        ? `${t('shopCaseRemaining').replace('{count}', String(tagCase.unowned_count))} · ${t('shopStarBonus').replace('{days}', String(caseBonus))}`
        : t('shopCaseRemaining').replace('{count}', String(tagCase.unowned_count));
    return (
      <ShopCheckoutModal
        title={tagCase.name}
        subtitle={checkoutSub}
        preview={showcase.length > 0 ? showcase : undefined}
        perks={
          <CheckoutPerksList starDays={caseBonus} discordKind={hasDiscordDrop ? 'case' : 'none'} />
        }
        productKind="tag_case"
        productRef={tagCase.id}
        prices={tagCase}
        methods={methods}
        onClose={() => setPaying(false)}
        onGranted={(order) => {
          setPaying(false);
          onOpened(order);
          setBonusDays(order.shop_result?.bonus_star_days ?? 0);
          if (order.shop_result?.opening) {
            setDrop(order.shop_result.opening);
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
      <div className="ts-modal" data-ui="tag-shop-case-modal">
        <div className="ts-modal__head">
          <div className="ts-modal__title-row">
            <h3 className="ts-modal__title">{tagCase.name}</h3>
            {tagCase.unowned_count > 0 ? (
              <span className="ts-chip">
                {t('shopCaseRemaining').replace('{count}', String(tagCase.unowned_count))}
              </span>
            ) : (
              <span className="ts-chip ts-chip--ok">{t('shopCaseCompleted')}</span>
            )}
            <StarBonusPill days={tagCase.star_bonus_days ?? 0} />
          </div>
          <button
            type="button"
            className="ts-icon-btn"
            aria-label={t('shopClose')}
            onClick={onClose}
          >
            <CloseIcon size={15} />
          </button>
        </div>

        {drop ? (
          <div className={`ts-drop-stage ts-drop-stage--${drop.rolled_rarity ?? 'legendary'}`}>
            <div className="ts-drop-stage__eyebrow">{t('shopCaseDropTitle')}</div>
            <div className="ts-drop-stage__reward">
              {drop.reward_kind === 'custom_tag_slot' ? (
                <span className="ts-jackpot">
                  <CrownIcon size={13} />
                  <span>{t('shopCaseJackpotLabel')}</span>
                </span>
              ) : (
                <CustomTagPill
                  label={drop.rolled_label ?? ''}
                  gradient={drop.rolled_gradient}
                  style={drop.rolled_style}
                />
              )}
            </div>
            {drop.rolled_rarity && (
              <span className="ts-chip">{t(rarityLabelKey(drop.rolled_rarity))}</span>
            )}
            {bonusDays > 0 && (
              <div className="ts-drop-stage__bonus">
                {t('shopStarBonusGranted').replace('{days}', String(bonusDays))}
              </div>
            )}
            <div className="ts-drop-stage__note">
              {drop.reward_kind === 'custom_tag_slot'
                ? t('shopCaseJackpotReady')
                : t('shopPurchaseDone')}
            </div>
            <button type="button" className="ts-btn ts-btn--primary ts-btn--full" onClick={onClose}>
              {t('shopClose')}
            </button>
          </div>
        ) : (
          <>
            {jackpotItem && (
              <div className="ts-loot-jackpot">
                <span className="ts-jackpot">
                  <CrownIcon size={11} />
                  <span>{t('shopCaseJackpotLabel')}</span>
                </span>
              </div>
            )}

            <div className="ts-loot-grid">
              {tagItems.map((item) => {
                const rarity = (item.rarity ?? 'common') as TagRarity;
                return (
                  <div
                    key={item.id}
                    className={`ts-loot-cell ts-loot-cell--${rarity}${item.owned ? ' is-owned' : ''}`}
                    title={t(rarityLabelKey(rarity))}
                  >
                    <CustomTagPill
                      label={item.label ?? ''}
                      gradient={item.gradient}
                      style={item.style}
                      compact
                    />
                    {item.owned ? (
                      <span className="ts-loot-check" title={t('shopOwned')}>
                        <CheckIcon size={11} />
                      </span>
                    ) : (
                      <span className="ts-loot-dot" />
                    )}
                  </div>
                );
              })}
            </div>

            <button
              type="button"
              className="ts-btn ts-btn--primary ts-btn--lg ts-btn--full"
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
          </>
        )}
      </div>
    </div>
  );
});
