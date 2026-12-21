import { memo, type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc } from '../../core';
import type { PayMethod, PayMethodId, ShopOrderView, ShopProductKind } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloseIcon, OpenExternalIcon, RefreshIcon } from '../../ui';
import { methodTitleKey } from '../format';
import { QrBox } from '../QrMatrix';
import {
  availableMethodsForPrices,
  formatOrderAmount,
  formatPriceForCurrency,
  type ShopPrices,
} from './format';

export const ShopCheckoutModal = memo(function ShopCheckoutModal({
  title,
  preview,
  productKind,
  productRef,
  prices,
  methods,
  onClose,
  onGranted,
}: {
  title: string;
  preview?: ReactNode;
  productKind: ShopProductKind;
  productRef: string | null;
  prices: ShopPrices;
  methods: ReadonlyArray<PayMethod>;
  onClose: () => void;
  onGranted: (order: ShopOrderView) => void;
}) {
  const t = useT();
  const eligible = useMemo(() => availableMethodsForPrices(methods, prices), [methods, prices]);
  const [selected, setSelected] = useState<PayMethodId | null>(() => eligible[0]?.id ?? null);
  const [order, setOrder] = useState<ShopOrderView | null>(null);
  const [creating, setCreating] = useState(false);
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const idempotencyRef = useRef<string>(
    typeof crypto !== 'undefined' && 'randomUUID' in crypto
      ? crypto.randomUUID()
      : `${Date.now()}-${Math.random().toString(16).slice(2)}`,
  );

  useEffect(() => {
    if (!selected && eligible[0]) {
      setSelected(eligible[0].id);
    }
  }, [eligible, selected]);

  const activeMethod = useMemo(
    () => eligible.find((m) => m.id === selected) ?? eligible[0] ?? null,
    [eligible, selected],
  );

  const selectedPrice = activeMethod ? formatPriceForCurrency(prices, activeMethod.currency) : null;

  const openPayUrl = useCallback((url: string) => {
    void rpc('pay.open_checkout_url', { url }).catch(() => {
      void rpc('opener.open_url', { url }).catch(() => {});
    });
  }, []);

  const pollOrder = useCallback(
    async (orderId: string, manual = false) => {
      if (manual) setChecking(true);
      try {
        const next = await rpc('ui.tags_shop_order', { order_id: orderId });
        setOrder(next);
        if (next.status === 'granted') {
          onGranted(next);
        }
      } catch (err) {
        if (manual) setError(err instanceof Error ? err.message : t('spCheckoutError'));
      } finally {
        if (manual) setChecking(false);
      }
    },
    [onGranted, t],
  );

  useEffect(() => {
    if (!order) return;
    if (order.status !== 'pending' && order.status !== 'unknown') return;
    const timer = window.setInterval(() => {
      void pollOrder(order.order_id);
    }, 2500);
    return () => window.clearInterval(timer);
  }, [order, pollOrder]);

  const startCheckout = useCallback(async () => {
    if (!activeMethod || creating) return;
    setCreating(true);
    setError(null);
    try {
      const created = await rpc('ui.tags_shop_checkout', {
        product_kind: productKind,
        product_ref: productRef,
        method: activeMethod.id,
        idempotency_key: idempotencyRef.current,
      });
      setOrder(created);
      if (created.status === 'granted') {
        onGranted(created);
      } else if (created.pay_url && !created.qr_matrix && !created.sbp_qr) {
        openPayUrl(created.pay_url);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : t('spCheckoutError'));
    } finally {
      setCreating(false);
    }
  }, [activeMethod, creating, onGranted, openPayUrl, productKind, productRef, t]);

  const isTerminalFail =
    order?.status === 'failed' || order?.status === 'expired' || order?.status === 'refunded';

  return (
    <div
      className="ts-modal-backdrop"
      role="dialog"
      aria-modal="true"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="ts-modal" data-ui="tag-shop-checkout-modal">
        <div className="ts-modal__head">
          <h3 className="ts-modal__title">{order ? t('shopCheckoutTitle') : title}</h3>
          <button
            type="button"
            className="ts-icon-btn"
            aria-label={t('shopClose')}
            onClick={onClose}
          >
            <CloseIcon size={16} />
          </button>
        </div>

        {preview && <div className="ts-modal__preview">{preview}</div>}

        {!order ? (
          <div className="ts-checkout-body">
            <div className="ts-field-label">{t('shopChooseMethod')}</div>
            {eligible.length === 0 ? (
              <div className="ts-empty-note">{t('shopNoMethods')}</div>
            ) : (
              <div className="ts-method-list">
                {eligible.map((method) => {
                  const priceLabel = formatPriceForCurrency(prices, method.currency);
                  const active = method.id === activeMethod?.id;
                  return (
                    <button
                      key={method.id}
                      type="button"
                      className={active ? 'ts-method-btn is-active' : 'ts-method-btn'}
                      onClick={() => setSelected(method.id)}
                    >
                      <span className="ts-method-btn__name">{t(methodTitleKey(method.id))}</span>
                      <span className="ts-method-btn__price">{priceLabel}</span>
                    </button>
                  );
                })}
              </div>
            )}

            {error && <div className="ts-error-box">{error}</div>}

            <div className="ts-modal__foot">
              <button type="button" className="ts-btn ts-btn--ghost" onClick={onClose}>
                {t('shopClose')}
              </button>
              <button
                type="button"
                className="ts-btn ts-btn--primary"
                disabled={!activeMethod || creating}
                onClick={() => void startCheckout()}
              >
                {creating
                  ? t('spCreating')
                  : t('shopPayButton').replace('{price}', selectedPrice ?? '')}
              </button>
            </div>
          </div>
        ) : (
          <div className="ts-checkout-body">
            <div className="ts-order-amount">
              {formatOrderAmount(order.amount_minor, order.currency)}
            </div>

            {(order.qr_matrix || order.sbp_qr) && !isTerminalFail && (
              <div className="ts-qr-wrap">
                <QrBox matrix={order.qr_matrix} size={172} />
                <div className="ts-order-hint">{t('spSbpStep1')}</div>
              </div>
            )}

            {isTerminalFail ? (
              <div className="ts-error-box">
                {order.status === 'expired' ? t('shopOrderExpired') : t('shopOrderFailed')}
                {order.reason ? ` (${order.reason})` : ''}
              </div>
            ) : (
              <div className="ts-order-status">{t('shopWaitingPay')}</div>
            )}

            {error && <div className="ts-error-box">{error}</div>}

            <div className="ts-order-actions">
              {order.pay_url && !isTerminalFail && (
                <button
                  type="button"
                  className="ts-btn ts-btn--primary"
                  onClick={() => openPayUrl(order.pay_url as string)}
                >
                  <OpenExternalIcon size={14} />
                  <span>{t('shopOpenPayLink')}</span>
                </button>
              )}
              {order.alt_links.map((alt) => (
                <button
                  key={`${alt.kind}-${alt.url}`}
                  type="button"
                  className="ts-btn ts-btn--ghost"
                  onClick={() => openPayUrl(alt.url)}
                >
                  <OpenExternalIcon size={14} />
                  <span>{alt.kind === 'app' ? t('spOpenInApp') : t('spOpenInWeb')}</span>
                </button>
              ))}
              {!isTerminalFail && (
                <button
                  type="button"
                  className="ts-btn ts-btn--ghost"
                  disabled={checking}
                  onClick={() => void pollOrder(order.order_id, true)}
                >
                  <RefreshIcon size={14} />
                  <span>{t('shopCheckStatus')}</span>
                </button>
              )}
              {isTerminalFail && (
                <button
                  type="button"
                  className="ts-btn ts-btn--primary"
                  onClick={() => {
                    setOrder(null);
                    setError(null);
                  }}
                >
                  {t('spRetry')}
                </button>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
});
