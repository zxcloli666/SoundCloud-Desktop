import { memo, type ReactNode, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PayAltKind, PayConfirmState } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { CloseIcon, LockIcon, OpenExternalIcon, RefreshIcon } from '../ui';
import { methodTitleKey, orderFailureKey } from './format';
import { QrBox } from './QrMatrix';
import { AccentSpinner, StarBtn, StarPanel } from './StarPrimitives';
import { MethodBadge, StarOrb } from './StarWidgets';
import { TimeRing } from './TimeRing';

const BANK_STEPS: ReadonlyArray<PayConfirmState> = ['opening', 'open', 'closed'];

const CONFIRM_LABEL: Record<PayConfirmState, MessageKey> = {
  opening: 'spConfirmOpening',
  open: 'spConfirmOpen',
  closed: 'spConfirmClosed',
  failed: 'spConfirmFailed',
};

const ALT_LABEL: Record<PayAltKind, MessageKey> = {
  app: 'spOpenInApp',
  web: 'spOpenInWeb',
  mini: 'spOpenInMini',
};

const StageLayout = memo(function StageLayout({
  'data-ui': ui,
  visual,
  title,
  hint,
  aside,
  children,
  onChangeMethod,
  fallback,
}: {
  'data-ui': string;
  visual: ReactNode;
  title: ReactNode;
  hint?: ReactNode;
  aside?: ReactNode;
  children?: ReactNode;
  onChangeMethod?: () => void;
  fallback?: { busy: boolean; onClick: () => void };
}) {
  const t = useT();
  return (
    <div data-ui={ui} className="sp-stage">
      <div className="sp-stage__visual">{visual}</div>
      <div className="sp-stage__body" aria-live="polite">
        <div className="sp-stage__head">
          <span className="sp-stage__title">{title}</span>
          {aside}
        </div>
        {hint && <div className="sp-stage__hint">{hint}</div>}
        {children && <div className="sp-stage__acts">{children}</div>}
        {(fallback || onChangeMethod) && (
          <div className="sp-stage__back">
            {fallback && (
              <StarBtn
                tone="quiet"
                act="pay-fallback"
                disabled={fallback.busy}
                onClick={fallback.onClick}
              >
                {t(fallback.busy ? 'spFallbackSwitching' : 'spFallbackProvider')}
              </StarBtn>
            )}
            {onChangeMethod && (
              <StarBtn tone="quiet" onClick={onChangeMethod}>
                {t('spChangeMethod')}
              </StarBtn>
            )}
          </div>
        )}
      </div>
    </div>
  );
});

const ConfirmStage = memo(function ConfirmStage({
  state,
  onChangeMethod,
}: {
  state: PayConfirmState;
  onChangeMethod: () => void;
}) {
  const t = useT();
  const failed = state === 'failed';
  const at = BANK_STEPS.indexOf(state);

  return (
    <StageLayout
      data-ui="star-pay-confirm"
      onChangeMethod={onChangeMethod}
      visual={
        <StarOrb tone={failed ? 'bad' : 'wait'}>
          {failed ? <CloseIcon size={20} /> : <LockIcon size={22} />}
        </StarOrb>
      }
      title={t(CONFIRM_LABEL[state])}
      hint={
        !failed && (
          <span className="sp-confirm-hint">
            {state === 'closed' && <span>{t('spConfirmClosedHint')}</span>}
            <span className="sp-confirm-bars">
              {BANK_STEPS.map((step, i) => (
                <span
                  key={step}
                  className={`sp-confirm-bar${i <= at ? ' is-lit' : ''}${i === at ? ' is-now' : ''}`}
                />
              ))}
            </span>
          </span>
        )
      }
    >
      {(state === 'closed' || failed) && (
        <StarBtn tone="primary" onClick={() => void rpc('pay.confirm_reopen').catch(() => {})}>
          <OpenExternalIcon size={14} />
          {t('spConfirmReopen')}
        </StarBtn>
      )}
    </StageLayout>
  );
});

export const PayStageBody = memo(function PayStageBody() {
  const t = useT();
  const view = useSlice('pay.order', (o) => o);
  const [qrRefreshing, setQrRefreshing] = useState(false);
  const [switching, setSwitching] = useState(false);
  const cancelOrder = () => void rpc('pay.checkout_cancel').catch(() => {});
  const openUrl = (url: string) => void rpc('pay.open_checkout_url', { url }).catch(() => {});
  const refreshQr = () => {
    if (qrRefreshing) return;
    setQrRefreshing(true);
    void rpc('pay.order_refresh_qr')
      .catch(() => {})
      .finally(() => setQrRefreshing(false));
  };
  const fallbackBusy = switching || Boolean(view?.fallback_loading);
  const triggerFallback = () => {
    if (fallbackBusy) return;
    setSwitching(true);
    void rpc('pay.fallback')
      .catch(() => {})
      .finally(() => setSwitching(false));
  };
  const fallbackAction = view?.fallback_available
    ? { busy: fallbackBusy, onClick: triggerFallback }
    : undefined;

  if (!view || view.phase === 'idle') return null;

  if (view.phase === 'refreshing' || view.phase === 'creating') {
    return (
      <StageLayout
        data-ui="star-pay-wait"
        onChangeMethod={view.phase === 'creating' ? cancelOrder : undefined}
        visual={
          <StarOrb tone="wait">
            <RefreshIcon size={22} />
          </StarOrb>
        }
        title={t(view.phase === 'refreshing' ? 'spQrRefreshing' : 'spCreating')}
      />
    );
  }

  if (view.phase === 'failed') {
    return (
      <StageLayout
        data-ui="star-pay-failed"
        onChangeMethod={cancelOrder}
        visual={
          <StarOrb tone="bad">
            <CloseIcon size={20} />
          </StarOrb>
        }
        title={t('spStatusFailed')}
        hint={t(orderFailureKey(view.failure))}
      >
        {view.relink ? (
          <StarBtn tone="primary" onClick={cancelOrder}>
            {t('spBindRelink')}
          </StarBtn>
        ) : (
          <StarBtn tone="primary" onClick={cancelOrder}>
            <RefreshIcon size={14} />
            {t('spRetry')}
          </StarBtn>
        )}
        {view.can_pay_once && (
          <StarBtn onClick={() => void rpc('pay.checkout_once').catch(() => {})}>
            {t('spBindPayOnce')}
          </StarBtn>
        )}
      </StageLayout>
    );
  }

  const action = view.action;
  const order = view.order;
  if (!action) return null;

  if (action.kind === 'confirm') {
    return <ConfirmStage state={action.state} onChangeMethod={cancelOrder} />;
  }

  if (action.kind === 'wait') {
    return (
      <StageLayout
        data-ui="star-pay-wait"
        onChangeMethod={!action.charging ? cancelOrder : undefined}
        fallback={!action.charging ? fallbackAction : undefined}
        visual={
          <StarOrb tone="wait">
            <AccentSpinner />
          </StarOrb>
        }
        title={t(action.charging ? 'spBindCharging' : 'spStatusWaiting')}
        aside={
          order ? <MethodBadge kind={order.method} linked={action.charging} size={28} /> : undefined
        }
      />
    );
  }

  const title = order ? t(methodTitleKey(order.method)) : t('spHowToPay');

  if (action.kind === 'qr') {
    const until = action.expires_at ?? order?.expires_at;
    return (
      <StageLayout
        data-ui="star-pay-qr"
        onChangeMethod={cancelOrder}
        fallback={fallbackAction}
        visual={<QrBox matrix={action.matrix} size={184} />}
        title={title}
        aside={until ? <TimeRing until={until} /> : undefined}
        hint={
          <>
            <ol className="sp-sbp-steps">
              {(['spSbpStep1', 'spSbpStep2', 'spSbpStep3'] as const).map((key, idx) => (
                <li key={key} className="sp-sbp-steps__item">
                  <span className="sp-step-num">{idx + 1}</span>
                  {t(key)}
                </li>
              ))}
            </ol>
            {order?.recurring && <p className="sp-sbp__note">{t('spQrRenewNote')}</p>}
          </>
        }
      >
        {action.can_refresh && (
          <StarBtn disabled={qrRefreshing} onClick={refreshQr}>
            <RefreshIcon size={13} />
            {t(qrRefreshing ? 'spQrRefreshing' : 'spQrRefresh')}
          </StarBtn>
        )}
        {action.url && (
          <StarBtn onClick={() => action.url && openUrl(action.url)}>
            {t('spOpenInBrowser')}
            <OpenExternalIcon size={13} />
          </StarBtn>
        )}
      </StageLayout>
    );
  }

  return (
    <StageLayout
      data-ui="star-pay-open"
      onChangeMethod={cancelOrder}
      fallback={fallbackAction}
      visual={
        <StarOrb tone="wait">
          <OpenExternalIcon size={22} />
        </StarOrb>
      }
      title={title}
      aside={order?.expires_at ? <TimeRing until={order.expires_at} /> : undefined}
      hint={t('spExternalHint')}
    >
      {action.alt.length > 1 ? (
        action.alt.map((target) => (
          <StarBtn key={target.kind} onClick={() => openUrl(target.url)}>
            {t(ALT_LABEL[target.kind])}
            <OpenExternalIcon size={13} />
          </StarBtn>
        ))
      ) : (
        <StarBtn tone="primary" onClick={() => openUrl(action.url)}>
          {t('spOpenCheckout')}
          <OpenExternalIcon size={14} />
        </StarBtn>
      )}
    </StageLayout>
  );
});

export const PayStage = memo(function PayStage() {
  return (
    <ProfileScope id="star-pay">
      <StarPanel data-ui="star-pay" className="sp-pay-panel">
        <PayStageBody />
      </StarPanel>
    </ProfileScope>
  );
});
