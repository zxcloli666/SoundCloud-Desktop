import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PayCardFailure, PayCardRetryMode, PayCardWorkerPhase } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { CheckIcon, CloseIcon } from '../ui';
import { CardFace, CardForm } from './CardForm';
import type { CardFields } from './cardFormat';
import { cardFailureKey } from './format';
import { StarBtn, StarTitle } from './StarPrimitives';
import { StarDone } from './StarWidgets';

const WORKER_ORDER: ReadonlyArray<PayCardWorkerPhase> = [
  'sending',
  'confirm',
  'checking',
  'linking',
];

const WORKER_LABEL: Record<PayCardWorkerPhase, MessageKey> = {
  sending: 'spCardStepSending',
  confirm: 'spCardStepConfirm',
  checking: 'spCardStepChecking',
  linking: 'spCardStepLinking',
};

const FINAL_FAILURES = new Set<PayCardFailure>(['unavailable', 'bundle', 'limit']);

const CardProgress = memo(function CardProgress({
  phase,
  via3ds,
}: {
  phase: PayCardWorkerPhase;
  via3ds: boolean;
}) {
  const t = useT();
  const steps = WORKER_ORDER.filter((s) => s !== 'confirm' || via3ds);
  const at = steps.indexOf(phase);

  return (
    <ol className="sp-card-steps" aria-live="polite">
      {steps.map((step, i) => {
        const done = i < at;
        const active = i === at;
        return (
          <li key={step} className="sp-card-steps__item">
            <span className={`sp-card-steps__dot${done ? ' is-done' : active ? ' is-active' : ''}`}>
              {done ? (
                <CheckIcon size={12} />
              ) : active ? (
                <span className="sp-card-steps__spin" />
              ) : null}
            </span>
            <span
              className={`sp-card-steps__text${active ? ' is-active' : done ? ' is-done' : ''}`}
            >
              {t(WORKER_LABEL[step])}
            </span>
          </li>
        );
      })}
    </ol>
  );
});

const CardFailed = memo(function CardFailed({
  reason,
  heldLast4,
  resendable,
  canOnce,
  onRetry,
  onOnce,
  onBack,
}: {
  reason: PayCardFailure;
  heldLast4: string | null;
  resendable: boolean;
  canOnce: boolean;
  onRetry: (mode: PayCardRetryMode) => void;
  onOnce: () => void;
  onBack: () => void;
}) {
  const t = useT();
  const retryable = !FINAL_FAILURES.has(reason);
  const mode: PayCardRetryMode =
    reason === 'in_use' || heldLast4 === null ? 'fresh' : resendable ? 'same' : 'edit';

  return (
    <div data-ui="star-card-failed" data-retry={mode} className="sp-card-failed">
      <div className="sp-card-failed__msg">
        <span className="sp-bad-dot">
          <CloseIcon size={14} />
        </span>
        <span className="sp-card-failed__text">{t(cardFailureKey(reason))}</span>
      </div>
      <div className="sp-card-failed__acts">
        {retryable ? (
          <StarBtn tone="primary" act="card-retry" onClick={() => onRetry(mode)}>
            {t(reason === 'in_use' ? 'spCardLinkOther' : 'spRetry')}
            {mode === 'same' && heldLast4 && (
              <span className="sp-card-failed__last4">•••• {heldLast4}</span>
            )}
          </StarBtn>
        ) : (
          <StarBtn onClick={onBack}>{t('spBack')}</StarBtn>
        )}
        {mode === 'same' && (
          <StarBtn tone="quiet" act="card-other" onClick={() => onRetry('fresh')}>
            {t('spCardLinkOther')}
          </StarBtn>
        )}
        {canOnce && <StarBtn onClick={onOnce}>{t('spBindPayOnce')}</StarBtn>}
        {retryable && (
          <StarBtn tone="quiet" onClick={onBack}>
            {t('spChangeMethod')}
          </StarBtn>
        )}
      </div>
    </div>
  );
});

export const CardPane = memo(function CardPane() {
  const t = useT();
  const view = useSlice('pay.card_link', (c) => c);
  const amount = useSlice('pay.chooser', (c) => c?.amount_text ?? null);
  const canOnce = useSlice('pay.chooser', (c) => c?.can_once ?? false);
  const phase = view?.phase ?? 'idle';

  const onSubmit = async (card: CardFields) => {
    await rpc('pay.card_link_submit', {
      number: card.number,
      expiry: card.expiry,
      cvv: card.cvv,
    }).catch(() => {});
  };
  const onRetry = (mode: PayCardRetryMode) => {
    void rpc('pay.card_link_retry', { mode }).catch(() => {});
  };
  const onBack = () => void rpc('pay.card_link_cancel').catch(() => {});
  const onOnce = () => void rpc('pay.checkout_once').catch(() => {});

  return (
    <ProfileScope id="star-card">
      <div data-ui="star-card-link" data-stage={phase}>
        <StarTitle>{t('spCardTitle')}</StarTitle>
        {phase === 'starting' && <CardFace busy />}
        {phase === 'form' && (
          <CardForm
            phase={phase}
            amount={view?.for_checkout ? amount : null}
            invalid={view?.invalid_fields ?? []}
            onSubmit={onSubmit}
            onCancel={onBack}
          />
        )}
        {phase === 'working' && (
          <div className="sp-card-working">
            <CardFace sealed />
            <div className="sp-card-working__side">
              <CardProgress
                phase={view?.worker_phase ?? 'sending'}
                via3ds={view?.via_3ds ?? false}
              />
              {view?.worker_phase === 'confirm' && (
                <span className="sp-card-working__hint">{t('spCardConfirmHint')}</span>
              )}
              <StarBtn size="sm" tone="quiet" onClick={onBack}>
                {t('spCardCancel')}
              </StarBtn>
            </div>
          </div>
        )}
        {phase === 'linked' && <StarDone>{t('spCardLinked')}</StarDone>}
        {phase === 'failed' && view?.failure && (
          <CardFailed
            reason={view.failure}
            heldLast4={view.held_last4}
            resendable={view.resendable}
            canOnce={Boolean(view.for_checkout && canOnce)}
            onRetry={onRetry}
            onOnce={onOnce}
            onBack={onBack}
          />
        )}
      </div>
    </ProfileScope>
  );
});
