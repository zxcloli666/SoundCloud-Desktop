import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PayPlan } from '../core/gen/rpc';
import { useT } from '../i18n';
import { SparklesIcon } from '../ui';
import { activePartnerAttribution, computePartnerDiscount } from './partner';

const EMPTY_PLANS: PayPlan[] = [];

export const PartnerBonusBanner = memo(function PartnerBonusBanner({
  forTrial = false,
  interactive = true,
}: {
  forTrial?: boolean;
  interactive?: boolean;
}) {
  const t = useT();
  const [busy, setBusy] = useState(false);
  const partner = useSlice('pay.partner', (p) => p ?? null);
  const chooser = useSlice('pay.chooser', (c) => c ?? null);
  const plans = useSlice('pay.plans', (p) => p?.plans ?? EMPTY_PLANS);

  const attr = activePartnerAttribution(partner, {
    offerId: chooser?.offer_id ?? null,
    hasRefBonus: chooser?.ref_bonus != null,
    isGift: forTrial ? false : (chooser?.receipt.is_gift ?? false),
    continueUntil: forTrial ? null : (chooser?.continue_until ?? null),
  });
  if (!attr) return null;

  const canSwitch =
    attr.allowed_choices.includes('days') && attr.allowed_choices.includes('discount');
  const discount = forTrial ? null : computePartnerDiscount(plans, chooser, partner);
  const discountMismatch = !forTrial && attr.choice === 'discount' && discount == null;

  const selectChoice = (choice: 'days' | 'discount') => {
    if (!interactive || busy || attr.choice === choice) return;
    setBusy(true);
    void rpc('pay.set_partner_choice', { choice })
      .catch(() => {})
      .finally(() => setBusy(false));
  };

  return (
    <div
      data-ui="star-partner-bonus"
      className={
        forTrial ? 'sp-partner-slot sp-partner-slot--trial star-in' : 'sp-partner-slot star-in'
      }
    >
      <div className="sp-partner-slot__head">
        <span className="sp-partner-slot__spark">
          <SparklesIcon size={15} />
        </span>
        <span className="sp-partner-slot__title">
          {t('spPartnerBonusFrom', { name: attr.partner_name })}
        </span>
      </div>

      {canSwitch ? (
        <div
          className="sp-partner-slot__pills"
          role="radiogroup"
          aria-label={t('spPartnerLineLabel')}
        >
          <button
            type="button"
            role="radio"
            aria-checked={attr.choice === 'days'}
            disabled={!interactive || busy}
            className={attr.choice === 'days' ? 'sp-partner-pill is-on' : 'sp-partner-pill'}
            onClick={() => selectChoice('days')}
          >
            {t('spPartnerChoiceDays', { days: attr.bonus_days })}
          </button>
          <button
            type="button"
            role="radio"
            aria-checked={attr.choice === 'discount'}
            disabled={!interactive || busy}
            className={attr.choice === 'discount' ? 'sp-partner-pill is-on' : 'sp-partner-pill'}
            onClick={() => selectChoice('discount')}
          >
            {t('spPartnerChoiceDiscount', { pct: attr.discount_pct })}
          </button>
        </div>
      ) : (
        <div className="sp-partner-slot__single">
          {attr.choice === 'discount'
            ? t('spPartnerChoiceDiscount', { pct: attr.discount_pct })
            : t('spPartnerChoiceDays', { days: attr.bonus_days })}
        </div>
      )}

      {discountMismatch && (
        <div className="sp-partner-slot__note">
          {t('spPartnerDiscountSoloOnly', { pct: attr.discount_pct })}
        </div>
      )}
    </div>
  );
});
