import { memo } from 'react';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { formatPayText } from '../star-moments/payText';
import { SparklesIcon } from '../ui';
import { methodTitleKey, monthsPlanKey, passDate, tierLabelKey } from './format';
import { OfferBar, OfferProof, OfferTimer } from './OfferCopy';
import { ReceiptActions, ReceiptExtras } from './ReceiptActions';
import { StarBadge } from './StarBadge';
import { GiftIcon } from './StarIcons';
import { LegalNote } from './StarWidgets';

const Line = memo(function Line({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <div className="sp-line">
      <span className="sp-line__label">{label}</span>
      <span className="sp-line__dots" aria-hidden="true" />
      <span className="sp-line__val sp-tabular">{value}</span>
    </div>
  );
});

const OfferSlot = memo(function OfferSlot() {
  const t = useT();
  const activeOfferId = useSlice('pay.chooser', (c) => c?.offer_id ?? null);
  const offer = useSlice('pay.offer', (o) => o?.offer ?? null);
  if (!activeOfferId || !offer || offer.id !== activeOfferId) return null;

  return (
    <ProfileScope id="star-offer">
      <div data-ui="star-offer" className="sp-offer-slot star-in">
        <div className="sp-offer-slot__row">
          <span className="sp-offer-slot__spark">
            <SparklesIcon size={18} />
          </span>
          <div className="sp-offer-slot__copy">
            {offer.proof && (
              <div className="sp-offer-slot__proof">
                <OfferProof offer={offer} />
              </div>
            )}
            <div className="sp-offer-slot__title">{formatPayText(offer.short, t)}</div>
            <div className="sp-offer-slot__timer">
              <OfferTimer endsAt={offer.ends_at} />
            </div>
          </div>
          {offer.list_price && <s className="sp-offer-slot__was sp-tabular">{offer.list_price}</s>}
        </div>
        {offer.ends_at !== null && (
          <div className="sp-offer-slot__bar">
            <OfferBar endsAt={offer.ends_at} windowSecs={offer.window_secs} />
          </div>
        )}
      </div>
    </ProfileScope>
  );
});

const ReceiptLines = memo(function ReceiptLines() {
  const t = useT();
  const step = useSlice('pay.chooser', (c) => c?.step ?? 'overview');
  const continueUntil = useSlice('pay.chooser', (c) => c?.continue_until ?? null);
  const activeOrder = useSlice('pay.order', (o) => o?.order ?? null);
  const tier = useSlice('pay.chooser', (c) => c?.receipt.tier ?? 'solo');
  const isGift = useSlice('pay.chooser', (c) => c?.receipt.is_gift ?? false);
  const chooserMonths = useSlice('pay.chooser', (c) => c?.receipt.months ?? 0);
  const chooserMethod = useSlice('pay.chooser', (c) => c?.receipt.method ?? null);
  const chooserRecurring = useSlice('pay.chooser', (c) => c?.receipt.recurring ?? false);
  const chooserRenewAt = useSlice('pay.chooser', (c) => c?.receipt.next_renew_at ?? null);
  const refDays = useSlice('pay.chooser', (c) => c?.receipt.ref_days ?? 0);

  const payingContinue = continueUntil != null && step === 'pay' && activeOrder != null;
  const shownTier = payingContinue ? activeOrder.tier : tier;
  const months = payingContinue ? 1 : chooserMonths;
  const method = payingContinue ? activeOrder.method : chooserMethod;
  const recurring = payingContinue ? true : chooserRecurring;
  const nextRenewAt = payingContinue ? continueUntil : chooserRenewAt;

  return (
    <div data-ui="star-receipt-lines" className="sp-lines">
      <Line
        label={t('spForWhom')}
        value={t(!payingContinue && isGift ? 'spRecipientGift' : tierLabelKey(shownTier))}
      />
      <Line label={t('spTerm')} value={months > 0 ? t(monthsPlanKey(months)) : '—'} />
      <Line label={t('spProviderTitle')} value={method ? t(methodTitleKey(method)) : '—'} />
      <Line label={t('spRenewTitle')} value={recurring ? passDate(nextRenewAt) : '—'} />
      {refDays > 0 && !payingContinue && (
        <Line
          label={t('spInviteCta')}
          value={<span className="sp-accent-text">{t('spRefApplied', { days: refDays })}</span>}
        />
      )}
    </div>
  );
});

const TrialLines = memo(function TrialLines() {
  const t = useT();
  const available = useSlice('pay.subscription', (s) => s?.trial?.available ?? false);
  const rawDays = useSlice('pay.subscription', (s) => s?.trial?.days ?? 0);
  const chooserDays = useSlice('pay.chooser', (c) => c?.trial_days ?? 0);
  const initialMinor = useSlice('pay.chooser', (c) => c?.trial_initial_minor ?? 0);
  const zeroText = useSlice('pay.chooser', (c) => c?.trial_zero_text ?? '');
  const blocked = useSlice('pay.chooser', (c) => c?.trial_blocked != null);
  const method = useSlice('pay.chooser', (c) => c?.trial_method ?? null);
  const nextAt = useSlice('pay.chooser', (c) => c?.trial_next_at ?? null);
  const days = !blocked && available ? chooserDays || rawDays : 0;
  const termValue =
    days > 0
      ? initialMinor > 0
        ? t('spTrialPaidCta', { count: days, price: zeroText })
        : t('spTrialCta', { count: days })
      : '-';

  return (
    <div data-ui="star-receipt-lines" className="sp-lines">
      <Line label={t('spForWhom')} value={t('spTierSolo')} />
      <Line label={t('spTerm')} value={termValue} />
      <Line
        label={t('spProviderTitle')}
        value={days > 0 && method ? t(methodTitleKey(method)) : '-'}
      />
      <Line label={t('spRenewTitle')} value={days > 0 ? passDate(nextAt) : '-'} />
    </div>
  );
});

const ReceiptTotal = memo(function ReceiptTotal() {
  const t = useT();
  const step = useSlice('pay.chooser', (c) => c?.step ?? 'overview');
  const amount = useSlice('pay.chooser', (c) => c?.receipt.amount_text ?? '');
  const paid = step === 'success';
  const offerId = useSlice('pay.chooser', (c) => c?.offer_id ?? null);
  const secondText = useSlice('pay.chooser', (c) => c?.offer_second_text ?? null);
  const renewsText = useSlice('pay.chooser', (c) => c?.offer_renews_text ?? null);
  const grantDays = useSlice('pay.chooser', (c) => c?.offer_grant_days ?? 0);
  const continueUntil = useSlice('pay.chooser', (c) => c?.continue_until ?? null);
  const continuePlan = useSlice('pay.subscription', (s) =>
    s?.status?.kind === 'relink' ? s.status.continue_plan : null,
  );
  const activeOrder = useSlice('pay.order', (o) => o?.order ?? null);
  const perMonth = useSlice('pay.chooser', (c) => {
    const picked = c?.plans.find((p) => p.selected);
    return picked?.per_month_text ?? null;
  });

  let shownAmount = amount;
  let subText: string | null = null;
  if (continueUntil != null) {
    if (continuePlan?.mode === 'bind_zero') {
      subText = continuePlan.amount_text
        ? t('spContinuePaidBindSub', {
            price: continuePlan.amount_text,
            date: passDate(continueUntil),
          })
        : t('spContinueZeroSub', { date: passDate(continueUntil) });
      if (step === 'pay') {
        const cur = activeOrder?.currency ?? 'RUB';
        shownAmount =
          continuePlan.amount_text ?? (cur === 'USD' ? '$0' : cur === 'XTR' ? '0 ★' : '0 ₽');
      }
    } else {
      subText = t('spContinuePrepaySub', { date: passDate(continueUntil) });
      if (step === 'pay' && continuePlan?.amount_text) {
        shownAmount = continuePlan.amount_text;
      }
    }
  } else if (offerId) {
    const twoMonths = grantDays >= 60;
    subText =
      secondText && renewsText
        ? t('spOfferReadoutLadder', { second: secondText, price: renewsText })
        : renewsText
          ? t(twoMonths ? 'spOfferReadoutTwo' : 'spOfferReadoutOne', { price: renewsText })
          : t(twoMonths ? 'spOfferReadoutPlainTwo' : 'spOfferReadoutPlainOne');
  } else if (perMonth) {
    subText = `${perMonth}${t('spPerMonth')}`;
  }

  return (
    <div data-ui="star-total" className="sp-total">
      <span className="sp-total__label">{t(paid ? 'spPaidTotal' : 'spToPay')}</span>
      <span className="sp-total__right">
        <span key={shownAmount} className="sp-total__amount sp-tabular star-in">
          {shownAmount || '—'}
        </span>
        {subText && <span className="sp-total__sub sp-tabular">{subText}</span>}
      </span>
    </div>
  );
});

const TrialTotal = memo(function TrialTotal() {
  const t = useT();
  const available = useSlice('pay.subscription', (s) => s?.trial?.available ?? false);
  const blocked = useSlice('pay.chooser', (c) => c?.trial_blocked != null);
  const zeroText = useSlice('pay.chooser', (c) => c?.trial_zero_text ?? '');
  const amount = useSlice('pay.chooser', (c) => c?.trial_amount_text ?? '');
  const open = !blocked && available;

  return (
    <div data-ui="star-total" className="sp-total">
      <span className="sp-total__label">{t('spToPay')}</span>
      <span className="sp-total__right">
        <span className="sp-total__amount sp-tabular">{open ? zeroText || '—' : '—'}</span>
        {open && amount && (
          <span className="sp-total__sub sp-tabular">{t('spTrialThen', { amount })}</span>
        )}
      </span>
    </div>
  );
});

const ReceiptHead = memo(function ReceiptHead() {
  const t = useT();
  const username = useSlice('auth.session', (s) => s?.user?.username ?? null);
  const isGift = useSlice('pay.chooser', (c) => c?.receipt.is_gift ?? false);

  return (
    <div className="sp-receipt__head">
      <StarBadge size="lg" />
      <span className="sp-receipt__user">{username ? `@${username}` : t('spGuestHandle')}</span>
      {isGift && (
        <span className="sp-receipt__gift">
          <GiftIcon size={15} />
        </span>
      )}
    </div>
  );
});

export const Receipt = memo(function Receipt() {
  const step = useSlice('pay.chooser', (c) => c?.step ?? 'overview');
  const choosing = step === 'overview' || step === 'method';
  const trial = step === 'trial';

  return (
    <ProfileScope id="star-receipt">
      <aside data-ui="star-receipt" className="sp-receipt">
        <ReceiptHead />
        <div className="sp-receipt__top">
          <OfferSlot />
          {trial ? <TrialLines /> : <ReceiptLines />}
        </div>
        <div className="sp-receipt__tear" aria-hidden="true">
          <span className="sp-receipt__notch sp-receipt__notch--l" />
          <span className="sp-receipt__notch sp-receipt__notch--r" />
        </div>
        <div className="sp-receipt__bot">
          {trial ? <TrialTotal /> : <ReceiptTotal />}
          <div className="sp-receipt__acts">
            <ReceiptActions />
          </div>
          {choosing && (
            <div className="sp-receipt__extras">
              <ReceiptExtras />
            </div>
          )}
          <LegalNote />
        </div>
      </aside>
    </ProfileScope>
  );
});
