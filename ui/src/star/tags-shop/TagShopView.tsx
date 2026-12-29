import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc } from '../../core';
import type { PayOrderSummary, ShopTagCase, ShopTagSku, TagShopPayload } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { TagPicker } from '../../tags/TagPicker';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { CloseIcon, PaletteIcon, RefreshIcon } from '../../ui';
import { CaseGrid } from './CaseGrid';
import { CaseOpeningModal } from './CaseOpeningModal';
import { rarityLabelKey } from './format';
import { ShopCheckoutModal } from './ShopCheckoutModal';
import { SkuCatalogGrid } from './SkuCatalogGrid';
import { CheckoutPerksList, isDiscordRoleRarity } from './TagPerksBadges';
import { TagPerksStrip } from './TagPerksStrip';
import './tags-shop.css';
import './tags-shop-ui.css';

export const TagShopView = memo(function TagShopView({
  onOpenStyle,
}: {
  onOpenStyle?: () => void;
}) {
  const t = useT();
  const [payload, setPayload] = useState<TagShopPayload | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const [buyingSku, setBuyingSku] = useState<ShopTagSku | null>(null);
  const [activeCase, setActiveCase] = useState<ShopTagCase | null>(null);
  const [notice, setNotice] = useState<{ text: string; openStyle?: boolean } | null>(null);
  const casesRef = useRef<HTMLDivElement | null>(null);

  const loadShop = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const next = await rpc('ui.tags_shop_load');
      setPayload(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : t('shopLoadError'));
    } finally {
      setLoading(false);
    }
  }, [t]);

  useEffect(() => {
    void loadShop();
  }, [loadShop]);

  const handleFulfilled = useCallback(
    (order: PayOrderSummary) => {
      setRefreshKey((k) => k + 1);
      const bonus = order.shop_result?.bonus_star_days ?? 0;
      const bonusSuffix =
        bonus > 0 ? ` ${t('shopStarBonusGranted').replace('{days}', String(bonus))}` : '';
      if (order.shop_result?.grant) {
        setNotice({ text: `${t('shopPurchaseDone')}${bonusSuffix}` });
      } else if (order.shop_result?.submission) {
        setNotice({ text: `${t('shopCaseJackpotReady')}${bonusSuffix}`, openStyle: true });
      }
      void loadShop();
    },
    [loadShop, t],
  );

  const focusCases = useCallback(() => {
    casesRef.current?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }, []);

  return (
    <div className="ts-page" data-ui="tag-shop-page">
      <div className="ts-dock">
        <div className="ts-dock__main">
          <span className="ts-dock__label">{t('shopMyTagsTitle')}</span>
          <TagPicker refreshKey={refreshKey} showEmptyHint />
        </div>
        <div className="ts-dock__acts">
          {onOpenStyle && (
            <button type="button" className="ts-btn ts-btn--ghost" onClick={onOpenStyle}>
              <PaletteIcon size={13} />
              <span>{t('styleOpenStudio')}</span>
            </button>
          )}
          <button
            type="button"
            className="ts-icon-btn"
            title={t('shopRefresh')}
            aria-label={t('shopRefresh')}
            disabled={loading}
            onClick={() => void loadShop()}
          >
            <RefreshIcon size={14} />
          </button>
        </div>
      </div>

      <TagPerksStrip payload={payload} />

      {notice && (
        <div className="ts-notice">
          <span>{notice.text}</span>
          <div className="ts-dock__acts">
            {notice.openStyle && onOpenStyle && (
              <button type="button" className="ts-btn ts-btn--primary" onClick={onOpenStyle}>
                {t('styleCustomTagAction')}
              </button>
            )}
            <button
              type="button"
              className="ts-icon-btn"
              aria-label={t('shopClose')}
              onClick={() => setNotice(null)}
            >
              <CloseIcon size={13} />
            </button>
          </div>
        </div>
      )}

      {loading && !payload && <div className="ts-state-box">{t('shopLoading')}</div>}

      {error && !payload && (
        <div className="ts-state-box ts-state-box--error">
          <span>{error}</span>
          <button type="button" className="ts-btn ts-btn--primary" onClick={() => void loadShop()}>
            {t('spRetry')}
          </button>
        </div>
      )}

      {payload && (
        <>
          <div ref={casesRef}>
            <CaseGrid
              cases={payload.cases}
              methods={payload.methods}
              onSelect={(tagCase) => setActiveCase(tagCase)}
            />
          </div>

          <SkuCatalogGrid
            skus={payload.skus}
            methods={payload.methods}
            onBuy={(sku) => setBuyingSku(sku)}
            onFocusCases={focusCases}
          />

          {activeCase && (
            <CaseOpeningModal
              tagCase={activeCase}
              methods={payload.methods}
              onClose={() => setActiveCase(null)}
              onOpened={handleFulfilled}
            />
          )}

          {buyingSku && (
            <ShopCheckoutModal
              title={buyingSku.label}
              subtitle={
                (buyingSku.star_bonus_days ?? 0) > 0
                  ? `${t(rarityLabelKey(buyingSku.rarity))} · ${t('shopStarBonus').replace('{days}', String(buyingSku.star_bonus_days))}`
                  : t(rarityLabelKey(buyingSku.rarity))
              }
              preview={
                <CustomTagPill
                  label={buyingSku.label}
                  gradient={buyingSku.gradient}
                  style={buyingSku.style}
                />
              }
              perks={
                <CheckoutPerksList
                  starDays={buyingSku.star_bonus_days ?? 0}
                  discordKind={isDiscordRoleRarity(buyingSku.rarity) ? 'catalog' : 'none'}
                  rarity={isDiscordRoleRarity(buyingSku.rarity) ? buyingSku.rarity : undefined}
                  tagLabel={buyingSku.label}
                />
              }
              productKind="tag_sku"
              productRef={buyingSku.id}
              prices={buyingSku}
              methods={payload.methods}
              onClose={() => setBuyingSku(null)}
              onGranted={(order) => {
                setBuyingSku(null);
                handleFulfilled(order);
              }}
            />
          )}
        </>
      )}
    </div>
  );
});
