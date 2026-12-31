import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import { APP_LINKS } from '../core/links';
import { useT } from '../i18n';
import { CheckIcon, CloseIcon, OpenExternalIcon, UsersIcon } from '../ui';
import { orderFailureKey, refFailureKey } from './format';
import { ArrowRightIcon, KeyRoundIcon } from './StarIcons';
import { AccentSpinner, StarBtn } from './StarPrimitives';

const PayButton = memo(function PayButton() {
  const t = useT();
  const methodId = useSlice('pay.chooser', (c) => c?.method_id ?? null);
  const picked = methodId != null;
  const isGift = useSlice('pay.chooser', (c) => c?.receipt.is_gift ?? false);
  const paying = useSlice('pay.chooser', (c) => c?.paying ?? false);
  const canPay = useSlice('pay.chooser', (c) => c?.can_pay ?? false);
  const needsLink = useSlice('pay.chooser', (c) => c?.needs_link ?? false);
  const continueUntil = useSlice('pay.chooser', (c) => c?.continue_until ?? null);
  const continuing = continueUntil != null && picked;

  return (
    <StarBtn
      tone="primary"
      size="lg"
      wide
      act="pay"
      disabled={!canPay}
      onClick={() =>
        void (
          continuing
            ? rpc('pay.continue_subscription', { method_id: methodId })
            : rpc('pay.checkout')
        ).catch(() => {})
      }
    >
      {paying ? (
        t('spCreating')
      ) : (
        <>
          {t(
            !picked
              ? 'spHowToPay'
              : continuing
                ? 'spContinueSubscription'
                : needsLink
                  ? 'spBindLinkPay'
                  : isGift
                    ? 'spGiftIgnite'
                    : 'spContinue',
          )}
          <ArrowRightIcon size={16} />
        </>
      )}
    </StarBtn>
  );
});

const PayError = memo(function PayError() {
  const t = useT();
  const error = useSlice('pay.chooser', (c) => c?.pay_error ?? null);
  const viaBind = useSlice('pay.chooser', (c) => c?.via_bind ?? false);
  const canOnce = useSlice('pay.chooser', (c) => c?.can_once ?? false);
  if (!error) return null;

  return (
    <>
      <span data-ui="star-pay-error" className="sp-error-text">
        {t(orderFailureKey(error))}
      </span>
      {viaBind && canOnce && (
        <StarBtn
          tone="quiet"
          size="sm"
          onClick={() => void rpc('pay.checkout_once').catch(() => {})}
        >
          {t('spBindPayOnce')}
        </StarBtn>
      )}
    </>
  );
});

const TrialButton = memo(function TrialButton() {
  const t = useT();
  const premium = useSlice('pay.subscription', (s) => s?.premium ?? false);
  const available = useSlice('pay.subscription', (s) => s?.trial?.available ?? false);
  const subDays = useSlice('pay.subscription', (s) => s?.trial?.days ?? 0);
  const chooserDays = useSlice('pay.chooser', (c) => c?.trial_days ?? 0);
  const initialMinor = useSlice('pay.chooser', (c) => c?.trial_initial_minor ?? 0);
  const initialText = useSlice('pay.chooser', (c) => c?.trial_zero_text ?? '');
  const isMember = useSlice('pay.shared', (s) => s?.role === 'member');
  const days = chooserDays || subDays;
  if (premium || isMember || !available || days <= 0) return null;

  return (
    <StarBtn
      wide
      act="trial"
      onClick={() => void rpc('pay.set_step', { step: 'trial' }).catch(() => {})}
    >
      {initialMinor > 0
        ? t('spTrialPaidCta', { count: days, price: initialText })
        : t('spTrialCta', { count: days })}
    </StarBtn>
  );
});

const ProgressChip = memo(function ProgressChip() {
  const t = useT();
  const step = useSlice('pay.chooser', (c) => c?.step ?? 'overview');
  const orderPhase = useSlice('pay.order', (o) => o?.phase ?? 'idle');
  const failed = step === 'pay' && orderPhase === 'failed';
  const done = step === 'success';

  const label = done
    ? 'spStatusPaid'
    : failed
      ? 'spStatusFailed'
      : step === 'pay'
        ? 'spStatusWaiting'
        : step === 'trial'
          ? 'spTrialTitle'
          : 'spBindLink';

  return (
    <div data-ui="star-progress" className={failed ? 'sp-progress is-failed' : 'sp-progress'}>
      {done ? (
        <span className="sp-accent-text">
          <CheckIcon size={16} />
        </span>
      ) : (
        step === 'pay' && !failed && <AccentSpinner />
      )}
      {t(label)}
    </div>
  );
});

const GetStarButton = memo(function GetStarButton() {
  const t = useT();
  return (
    <StarBtn
      tone="primary"
      size="lg"
      wide
      onClick={() => void rpc('pay.set_step', { step: 'overview' }).catch(() => {})}
    >
      {t('starMomentGetStar')}
      <ArrowRightIcon size={16} />
    </StarBtn>
  );
});

export const ReceiptActions = memo(function ReceiptActions() {
  const step = useSlice('pay.chooser', (c) => c?.step ?? 'overview');
  const orderPhase = useSlice('pay.order', (o) => o?.phase ?? 'idle');
  const trialBlocked = useSlice('pay.chooser', (c) => c?.trial_blocked != null);
  const trialAvailable = useSlice('pay.subscription', (s) => s?.trial?.available ?? false);
  const trialMethod = useSlice('pay.chooser', (c) => c?.trial_method != null);

  if (step === 'overview' || step === 'method' || (step === 'pay' && orderPhase === 'idle')) {
    return (
      <>
        <PayButton />
        <PayError />
        <TrialButton />
      </>
    );
  }
  if (step === 'trial') {
    return trialBlocked || !trialAvailable || !trialMethod ? <GetStarButton /> : <ProgressChip />;
  }
  if (step === 'pay' || step === 'card' || step === 'sbp' || step === 'success') {
    return <ProgressChip />;
  }
  return <GetStarButton />;
});

const RefCode = memo(function RefCode() {
  const t = useT();
  const value = useSlice('pay.chooser', (c) => c?.ref_bonus ?? null);
  const checking = useSlice('pay.growth', (g) => g?.ref_checking ?? false);
  const error = useSlice('pay.growth', (g) => g?.ref_error ?? null);
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState('');

  if (value) {
    return (
      <span className="sp-ref-badge star-in">
        <span className="sp-accent-text">
          <CheckIcon size={13} />
        </span>
        {t('spRefApplied', { days: value.days })}
        <button
          type="button"
          aria-label={t('spBindRemove')}
          className="sp-ref-badge__clear"
          onClick={() => void rpc('pay.set_ref_bonus', { bonus: null }).catch(() => {})}
        >
          <CloseIcon size={10} />
        </button>
      </span>
    );
  }

  if (!open) {
    return (
      <StarBtn size="sm" tone="quiet" onClick={() => setOpen(true)}>
        {t('spRefHave')}
      </StarBtn>
    );
  }

  const code = draft.trim();

  return (
    <form
      className="sp-ref-form star-in"
      onSubmit={(event) => {
        event.preventDefault();
        if (code) void rpc('pay.check_ref', { code }).catch(() => {});
      }}
    >
      <div className="sp-ref-form__row">
        <input
          value={draft}
          onChange={(e) => setDraft(e.target.value.toUpperCase())}
          placeholder={t('spRefPlaceholder')}
          maxLength={16}
          className={error ? 'sp-ref-input is-bad' : 'sp-ref-input'}
        />
        <StarBtn size="sm" submit disabled={!code || checking}>
          {t('spRefApply')}
        </StarBtn>
      </div>
      {error && <span className="sp-error-text">{t(refFailureKey(error))}</span>}
    </form>
  );
});

export const ReceiptExtras = memo(function ReceiptExtras() {
  const t = useT();
  const premium = useSlice('pay.subscription', (s) => s?.premium ?? false);
  const plain = useSlice(
    'pay.chooser',
    (c) => !c?.receipt.is_gift && (c?.tier ?? 'solo') === 'solo',
  );
  const hasOffer = useSlice('pay.chooser', (c) => c?.offer_id != null);

  return (
    <div data-ui="star-extras" className="sp-extras">
      <StarBtn
        size="sm"
        tone="quiet"
        act="redeem"
        onClick={() => void rpc('pay.set_step', { step: 'redeem' }).catch(() => {})}
      >
        <KeyRoundIcon size={13} />
        {t('spHaveCode')}
      </StarBtn>
      <StarBtn
        size="sm"
        tone="quiet"
        act="invite"
        onClick={() => void rpc('pay.set_step', { step: 'invite' }).catch(() => {})}
      >
        <UsersIcon size={13} />
        {t('spInviteLink')}
      </StarBtn>
      <StarBtn
        size="sm"
        tone="quiet"
        act="portal"
        onClick={() => void rpc('opener.open_url', { url: APP_LINKS.portal }).catch(() => {})}
      >
        <OpenExternalIcon size={13} />
        {t('spPortalLink')}
      </StarBtn>
      {!premium && plain && !hasOffer && <RefCode />}
    </div>
  );
});
