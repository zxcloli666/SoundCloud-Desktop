import { memo, type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { PayMethod, PayMethodId, PayOrderSummary, ShopProductKind } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloseIcon } from '../../ui';
import { PayStageBody } from '../PayStage';
import { MethodChoice } from '../StarWidgets';
import { availableMethodsForPrices, formatPriceForCurrency, type ShopPrices } from './format';
import '../star-method.css';
import '../star-pay.css';
import './tags-shop-modal.css';
import './tags-shop-checkout.css';

export const ShopCheckoutModal = memo(function ShopCheckoutModal({
  title,
  subtitle,
  preview,
  perks,
  productKind,
  productRef,
  prices,
  methods,
  onClose,
  onGranted,
}: {
  title: string;
  subtitle?: string;
  preview?: ReactNode;
  perks?: ReactNode;
  productKind: ShopProductKind;
  productRef: string | null;
  prices: ShopPrices;
  methods: ReadonlyArray<PayMethod>;
  onClose: () => void;
  onGranted: (order: PayOrderSummary) => void;
}) {
  const t = useT();
  const orderView = useSlice('pay.order', (o) => o);
  const eligible = useMemo(() => availableMethodsForPrices(methods, prices), [methods, prices]);
  const [selected, setSelected] = useState<PayMethodId | null>(() => eligible[0]?.id ?? null);
  const hadOrderRef = useRef(false);
  const handledOrderIdRef = useRef<string | null>(null);

  const inOrder = Boolean(orderView?.shop && orderView.phase !== 'idle');
  const creating = Boolean(orderView?.shop && orderView.phase === 'creating');

  useEffect(() => {
    if (!selected && eligible[0]) {
      setSelected(eligible[0].id);
    }
  }, [eligible, selected]);

  useEffect(() => {
    return () => {
      if (hadOrderRef.current) {
        hadOrderRef.current = false;
        void rpc('pay.checkout_cancel').catch(() => {});
      }
    };
  }, []);

  useEffect(() => {
    if (!orderView?.shop || orderView.phase !== 'granted' || !orderView.order) return;
    if (handledOrderIdRef.current === orderView.order.order_id) return;
    handledOrderIdRef.current = orderView.order.order_id;
    hadOrderRef.current = false;
    void rpc('ui.tags_refresh_me').catch(() => {});
    if ((orderView.order.shop_result?.bonus_star_days ?? 0) > 0) {
      void rpc('pay.refresh_subscription').catch(() => {});
    }
    onGranted(orderView.order);
    void rpc('pay.checkout_cancel').catch(() => {});
  }, [onGranted, orderView]);

  const handleClose = useCallback(() => {
    if (hadOrderRef.current || inOrder) {
      hadOrderRef.current = false;
      void rpc('pay.checkout_cancel').catch(() => {});
    }
    onClose();
  }, [inOrder, onClose]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') handleClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [handleClose]);

  const activeMethod = useMemo(
    () => eligible.find((m) => m.id === selected) ?? eligible[0] ?? null,
    [eligible, selected],
  );

  const selectedPrice = activeMethod ? formatPriceForCurrency(prices, activeMethod.currency) : null;
  const stageAmount = orderView?.order?.formatted_amount ?? selectedPrice;

  const startCheckout = useCallback(() => {
    if (!activeMethod || creating) return;
    hadOrderRef.current = true;
    handledOrderIdRef.current = null;
    void rpc('pay.shop_checkout', {
      product_kind: productKind,
      product_ref: productRef,
      method: activeMethod.id,
    }).catch(() => {});
  }, [activeMethod, creating, productKind, productRef]);

  return (
    <div
      className="ts-modal-backdrop"
      role="dialog"
      aria-modal="true"
      onClick={(e) => {
        if (e.target === e.currentTarget) handleClose();
      }}
    >
      <div
        className={inOrder ? 'ts-modal ts-co-modal ts-co-modal--stage' : 'ts-modal ts-co-modal'}
        data-ui="tag-shop-checkout-modal"
      >
        <div className="ts-co-head">
          <div className="ts-co-head__copy">
            <h3 className="ts-co-head__title">{title}</h3>
            {inOrder
              ? stageAmount && <span className="ts-co-head__amount">{stageAmount}</span>
              : subtitle && <span className="ts-co-head__sub">{subtitle}</span>}
          </div>
          <button
            type="button"
            className="ts-icon-btn"
            aria-label={t('shopClose')}
            onClick={handleClose}
          >
            <CloseIcon size={15} />
          </button>
        </div>

        {preview && !inOrder && <div className="ts-co-showcase">{preview}</div>}
        {perks && !inOrder && perks}

        {inOrder ? (
          <div className="ts-co-stage">
            <PayStageBody />
          </div>
        ) : (
          <div className="ts-co-body">
            <div className="ts-field-label">{t('shopChooseMethod')}</div>
            {eligible.length === 0 ? (
              <div className="ts-empty-note">{t('shopNoMethods')}</div>
            ) : (
              <div className="ts-co-methods">
                {eligible.map((method) => (
                  <MethodChoice
                    key={method.id}
                    id={method.id}
                    on={method.id === activeMethod?.id}
                    price={formatPriceForCurrency(prices, method.currency)}
                    onPick={setSelected}
                  />
                ))}
              </div>
            )}

            <div className="ts-co-foot">
              <button
                type="button"
                className="ts-btn ts-btn--ghost ts-co-foot__cancel"
                onClick={handleClose}
              >
                {t('shopClose')}
              </button>
              <button
                type="button"
                className="ts-btn ts-btn--primary ts-co-foot__pay"
                disabled={!activeMethod || creating}
                onClick={startCheckout}
              >
                {t('shopPayButton').replace('{price}', selectedPrice ?? '')}
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
});
