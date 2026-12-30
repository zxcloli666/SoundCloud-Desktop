import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc } from '../../core';
import type {
  GiftBoxCheckoutBody,
  GiftBoxOrderView,
  GiftBoxPublicView,
  PayMethod,
  PayMethodId,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloseIcon } from '../../ui';
import { methodTitleKey } from '../format';
import { MethodGlyph } from '../MethodGlyph';
import { QrBox } from '../QrMatrix';
import { StarBtn } from '../StarPrimitives';
import { CopyBtn } from '../StarWidgets';
import { BoxStage3D } from './BoxStage3D';
import { formatGiftPrice } from './format';

export const BoxCheckoutModal = memo(function BoxCheckoutModal({
  payload,
  prices,
  methods,
  theme,
  onClose,
  onSealed,
}: {
  payload: Omit<GiftBoxCheckoutBody, 'method'>;
  prices: { rub: number; usdCents: number; xtr: number };
  methods: ReadonlyArray<PayMethod>;
  theme: string;
  onClose: () => void;
  onSealed: (box: GiftBoxPublicView) => void;
}) {
  const t = useT();
  const [methodId, setMethodId] = useState<PayMethodId | null>(() => methods[0]?.id ?? null);
  const [order, setOrder] = useState<GiftBoxOrderView | null>(null);
  const [sealed, setSealed] = useState<GiftBoxPublicView | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pollRef = useRef<number | null>(null);

  const stopPoll = useCallback(() => {
    if (pollRef.current !== null) {
      window.clearTimeout(pollRef.current);
      pollRef.current = null;
    }
  }, []);

  useEffect(() => () => stopPoll(), [stopPoll]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  const pollOrder = useCallback(
    (orderId: string) => {
      stopPoll();
      const tick = async () => {
        try {
          const next = await rpc('ui.gift_box_order', { order_id: orderId });
          setOrder(next);
          if (next.status === 'granted' && next.gift_box) {
            setSealed(next.gift_box);
            onSealed(next.gift_box);
            return;
          }
          if (next.status === 'failed' || next.status === 'expired') {
            setError(next.reason ?? t('gbPayError'));
            return;
          }
        } catch {
          // keep polling
        }
        pollRef.current = window.setTimeout(() => void tick(), 2500);
      };
      pollRef.current = window.setTimeout(() => void tick(), 2500);
    },
    [onSealed, stopPoll, t],
  );

  const startPay = useCallback(async () => {
    if (!methodId || busy) return;
    setBusy(true);
    setError(null);
    try {
      const next = await rpc('ui.gift_box_checkout', { ...payload, method: methodId });
      setOrder(next);
      if (next.status === 'granted' && next.gift_box) {
        setSealed(next.gift_box);
        onSealed(next.gift_box);
      } else {
        if (next.action_type === 'open' && next.pay_url) {
          void rpc('opener.open_url', { url: next.pay_url }).catch(() => {});
        }
        pollOrder(next.order_id);
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : t('gbPayError'));
    } finally {
      setBusy(false);
    }
  }, [busy, methodId, onSealed, payload, pollOrder, t]);

  const activeMethod = methods.find((m) => m.id === methodId) ?? methods[0];
  const priceText = activeMethod
    ? formatGiftPrice(prices.rub, prices.usdCents, prices.xtr, activeMethod.currency)
    : '';

  return (
    <div className="sgb-modal-backdrop" role="dialog" aria-modal="true" onClick={onClose}>
      <div className="sgb-modal" onClick={(e) => e.stopPropagation()}>
        <div className="sgb-modal__head">
          <h3 className="sgb-card__title">
            {sealed ? t('gbReadyTitle') : order ? t('gbPayWaiting') : t('gbCheckoutTitle')}
          </h3>
          <button
            type="button"
            className="ts-icon-btn"
            aria-label={t('shopClose')}
            onClick={onClose}
          >
            <CloseIcon size={14} />
          </button>
        </div>

        {sealed ? (
          <>
            <BoxStage3D theme={sealed.theme || theme} open burstKey={1} />
            <p className="sgb-plan-btn__sub">{t('gbReadySub')}</p>
            <div className="sgb-share-box">{sealed.share_url}</div>
            <div className="sgb-mine-acts">
              <CopyBtn text={sealed.share_url} label={t('gbCopyLink')} tone="primary" size="sm" />
              <CopyBtn
                text={sealed.code}
                label={`${t('gbCopyCode')}: ${sealed.code}`}
                tone="ghost"
                size="sm"
              />
            </div>
          </>
        ) : order ? (
          <div style={{ textAlign: 'center', display: 'grid', gap: 12, justifyItems: 'center' }}>
            {order.qr_matrix && <QrBox matrix={order.qr_matrix} size={184} />}
            <p className="sgb-plan-btn__sub">
              {order.qr_matrix ? t('gbPayScanQr') : t('gbPayInBrowser')}
            </p>
            {order.pay_url && (
              <StarBtn
                tone="primary"
                onClick={() => void rpc('opener.open_url', { url: order.pay_url! }).catch(() => {})}
              >
                {t('gbOpenCheckout')}
              </StarBtn>
            )}
          </div>
        ) : (
          <>
            <div className="sgb-methods">
              {methods.map((m) => (
                <button
                  key={m.id}
                  type="button"
                  className={m.id === methodId ? 'sgb-method-btn is-on' : 'sgb-method-btn'}
                  onClick={() => setMethodId(m.id)}
                >
                  <MethodGlyph kind={m.id} />
                  <span>{t(methodTitleKey(m.id))}</span>
                </button>
              ))}
            </div>
            {error && <p className="sgb-err">{error}</p>}
            <StarBtn
              tone="primary"
              disabled={busy || !activeMethod}
              onClick={() => void startPay()}
            >
              {busy ? t('gbCreatingOrder') : `${t('gbPayAndSeal')} · ${priceText}`}
            </StarBtn>
          </>
        )}
      </div>
    </div>
  );
});
