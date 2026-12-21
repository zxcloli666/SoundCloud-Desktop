import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc } from '../../core';
import type { ShopOrderView, ShopTagCase, ShopTagSku, TagShopPayload } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { TagPicker } from '../../tags/TagPicker';
import { CustomTagPill } from '../../tags/UserTagBadge';
import { RefreshIcon } from '../../ui';
import { CaseGrid } from './CaseGrid';
import { CaseOpeningModal } from './CaseOpeningModal';
import { CustomTagPanel } from './CustomTagPanel';
import { ShopCheckoutModal } from './ShopCheckoutModal';
import { SkuCatalogGrid } from './SkuCatalogGrid';
import './tags-shop.css';

export const TagShopView = memo(function TagShopView() {
  const t = useT();
  const [payload, setPayload] = useState<TagShopPayload | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const [buyingSku, setBuyingSku] = useState<ShopTagSku | null>(null);
  const [buyingCustom, setBuyingCustom] = useState(false);
  const [activeCase, setActiveCase] = useState<ShopTagCase | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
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
    (order: ShopOrderView) => {
      setRefreshKey((k) => k + 1);
      if (order.shopResult?.grant) {
        setNotice(t('shopPurchaseDone'));
      } else if (order.shopResult?.submission) {
        setNotice(t('shopCaseJackpotReady'));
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
      <div className="ts-hero">
        <p className="ts-hero__sub">{t('shopSubtitle')}</p>
        <button
          type="button"
          className="ts-btn ts-btn--ghost"
          disabled={loading}
          onClick={() => void loadShop()}
        >
          <RefreshIcon size={14} />
          <span>{t('shopRefresh')}</span>
        </button>
      </div>

      {notice && (
        <div className="ts-notice">
          <span>{notice}</span>
          <button type="button" className="ts-btn ts-btn--ghost" onClick={() => setNotice(null)}>
            {t('shopClose')}
          </button>
        </div>
      )}

      <section className="ts-section ts-picker-card">
        <h2 className="ts-section__title">{t('shopMyTagsTitle')}</h2>
        <TagPicker refreshKey={refreshKey} showEmptyHint />
      </section>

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

          <CustomTagPanel
            config={payload.custom_tag}
            methods={payload.methods}
            onBuySlot={() => setBuyingCustom(true)}
            onSubmitted={() => {
              setRefreshKey((k) => k + 1);
              void loadShop();
            }}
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
              preview={
                <CustomTagPill
                  label={buyingSku.label}
                  gradient={buyingSku.gradient}
                  style={buyingSku.style}
                />
              }
              productKind="tag_sku"
              productRef={buyingSku.slug}
              prices={buyingSku}
              methods={payload.methods}
              onClose={() => setBuyingSku(null)}
              onGranted={(order) => {
                setBuyingSku(null);
                handleFulfilled(order);
              }}
            />
          )}

          {buyingCustom && (
            <ShopCheckoutModal
              title={t('shopCustomTitle')}
              productKind="custom_tag_slot"
              productRef={null}
              prices={payload.custom_tag}
              methods={payload.methods}
              onClose={() => setBuyingCustom(false)}
              onGranted={(order) => {
                setBuyingCustom(false);
                handleFulfilled(order);
              }}
            />
          )}
        </>
      )}
    </div>
  );
});
