import { useCallback, useLayoutEffect, useRef, useState } from 'react';
import { rpc, useVisibleInterval } from '../../core';
import type { PayMethod, ShopOrderView, ShopProductKind } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { checkoutSession } from './checkoutSession';

export function useCheckout(
  productKind: ShopProductKind,
  productRef: string | null,
  activeMethod: PayMethod | null,
  onGranted: (order: ShopOrderView) => void,
  onClose: () => void,
) {
  const t = useT();
  const [session] = useState(checkoutSession);
  useLayoutEffect(() => session.open(), [session]);
  function close() {
    session.close();
    onClose();
  }
  function retry() {
    setOrder(null);
    setError(null);
  }
  const [order, setOrder] = useState<ShopOrderView | null>(null);
  const [creating, setCreating] = useState(false);
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const idempotencyRef = useRef<string>(
    typeof crypto !== 'undefined' && 'randomUUID' in crypto
      ? crypto.randomUUID()
      : `${Date.now()}-${Math.random().toString(16).slice(2)}`,
  );

  const openPayUrl = useCallback(
    (url: string) => {
      void rpc('pay.open_checkout_url', { url }).catch(() => {
        if (session.active()) void rpc('opener.open_url', { url }).catch(() => {});
      });
    },
    [session],
  );

  const pollOrder = useCallback(
    async (orderId: string, manual = false) => {
      if (!session.begin()) return;
      setChecking(true);
      try {
        const next = await rpc('ui.tags_shop_order', { order_id: orderId });
        if (!session.active() || next.order_id !== orderId) return;
        setOrder(next);
        if (next.status === 'granted') {
          session.close();
          onGranted(next);
        }
      } catch (err) {
        if (session.active() && manual)
          setError(err instanceof Error ? err.message : t('spCheckoutError'));
      } finally {
        session.finish();
        if (session.active()) setChecking(false);
      }
    },
    [onGranted, t, session],
  );

  useVisibleInterval(
    order?.status === 'pending' || order?.status === 'unknown',
    () => {
      if (order) void pollOrder(order.order_id);
    },
    2500,
  );

  const startCheckout = useCallback(async () => {
    if (!activeMethod || !session.begin()) return;
    setCreating(true);
    setError(null);
    try {
      const created = await rpc('ui.tags_shop_checkout', {
        product_kind: productKind,
        product_ref: productRef,
        method: activeMethod.id,
        idempotency_key: idempotencyRef.current,
      });
      if (!session.active()) return;
      setOrder(created);
      if (created.status === 'granted') {
        session.close();
        onGranted(created);
      } else if (created.pay_url && !created.qr_matrix && !created.sbp_qr) {
        openPayUrl(created.pay_url);
      }
    } catch (err) {
      if (session.active()) setError(err instanceof Error ? err.message : t('spCheckoutError'));
    } finally {
      session.finish();
      if (session.active()) setCreating(false);
    }
  }, [activeMethod, onGranted, openPayUrl, productKind, productRef, t, session]);

  return { order, creating, checking, error, openPayUrl, pollOrder, startCheckout, retry, close };
}
