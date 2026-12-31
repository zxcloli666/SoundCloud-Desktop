import { memo } from 'react';
import type { PayMethod, ShopTagSku } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CheckIcon, ClockIcon, SparklesIcon } from '../../ui';
import { type CatalogDensity, isExclusiveSku, isSoldOutSku } from './catalogLogic';
import { formatCatalogPrice, formatTimeLeft, rarityLabelKey } from './format';
import { DiscordRolePill, isDiscordRoleRarity, StarBonusPill } from './TagPerksBadges';

export const SkuTile = memo(function SkuTile({
  sku,
  methods,
  nowMs,
  density,
  showExclusiveMark,
  onBuy,
  onFocusCases,
}: {
  sku: ShopTagSku;
  methods: ReadonlyArray<PayMethod>;
  nowMs: number;
  density: CatalogDensity;
  showExclusiveMark: boolean;
  onBuy: (sku: ShopTagSku) => void;
  onFocusCases: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const exclusive = isExclusiveSku(sku);
  const timeLeft = formatTimeLeft(sku.ends_at, lang, nowMs);
  const priceLabel = formatCatalogPrice(sku, methods);
  const soldOut = isSoldOutSku(sku);
  const hasStock = sku.stock_limit != null && sku.remaining_stock != null;
  const compact = density === 'compact';

  const classes = [
    'ts-tile',
    `ts-tile--${sku.rarity}`,
    exclusive && 'ts-tile--exclusive',
    compact && 'ts-tile--compact',
    sku.owned && 'ts-tile--owned',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <article data-sku-id={sku.id} className={classes}>
      <div className="ts-tile__top">
        <span className="ts-rarity-dot">{t(rarityLabelKey(sku.rarity))}</span>
        <div className="ts-tile__meta">
          {timeLeft && (
            <span className="ts-time-pill">
              <ClockIcon size={10} />
              <span>{timeLeft}</span>
            </span>
          )}
          {!timeLeft && showExclusiveMark && exclusive && (
            <span className="ts-time-pill">
              <SparklesIcon size={10} />
            </span>
          )}
          {hasStock && (
            <span className="ts-meta-line">
              {sku.remaining_stock}/{sku.stock_limit}
            </span>
          )}
        </div>
      </div>

      <div className="ts-tile__stage">
        <CustomTagPill
          label={sku.label}
          gradient={sku.gradient}
          style={sku.style}
          compact={compact}
        />
        {((!sku.owned && sku.sale_mode !== 'case_only' && (sku.star_bonus_days ?? 0) > 0) ||
          isDiscordRoleRarity(sku.rarity)) && (
          <div className="ts-tile__perks">
            {!sku.owned && sku.sale_mode !== 'case_only' && (
              <StarBonusPill days={sku.star_bonus_days ?? 0} compact={compact} />
            )}
            {isDiscordRoleRarity(sku.rarity) && (
              <DiscordRolePill rarity={sku.rarity} compact={compact} />
            )}
          </div>
        )}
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
              {soldOut ? t('shopSoldOut') : sku.available ? t('shopBuy') : t('shopUnavailable')}
            </button>
          </>
        )}
      </div>
    </article>
  );
});
