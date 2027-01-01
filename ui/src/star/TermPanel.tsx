import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { PayPlan, PayPlanItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CheckIcon, SparklesIcon } from '../ui';
import { monthsPlanKey, passDate } from './format';
import { computePartnerDiscount, type PartnerDiscount } from './partner';
import { type ChooserSwitchSnap, formatRenewalPlan, switchRenewalNoticeKey } from './renewalFormat';
import { StarLabel, StarPanel } from './StarPrimitives';

const EMPTY_PLANS: PayPlanItem[] = [];
const EMPTY_RAW_PLANS: PayPlan[] = [];

function samePlans(a: PayPlanItem[], b: PayPlanItem[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    const x = a[i];
    const y = b[i];
    if (
      !x ||
      !y ||
      x.id !== y.id ||
      x.months !== y.months ||
      x.savings_pct !== y.savings_pct ||
      x.price_text !== y.price_text ||
      x.list_price_text !== y.list_price_text ||
      x.per_month_text !== y.per_month_text ||
      x.selected !== y.selected ||
      x.promo_discount_pct !== y.promo_discount_pct ||
      (x.bonus_tag?.case_id ?? null) !== (y.bonus_tag?.case_id ?? null)
    ) {
      return false;
    }
  }
  return true;
}

const OfferCaptionLeaf = memo(function OfferCaptionLeaf() {
  const t = useT();
  const offerId = useSlice('pay.chooser', (c) => c?.offer_id ?? null);
  const renewsText = useSlice('pay.chooser', (c) => c?.offer_renews_text ?? null);
  const grantDays = useSlice('pay.chooser', (c) => c?.offer_grant_days ?? 0);
  if (!offerId) return null;
  const twoMonths = grantDays >= 60;
  if (!renewsText) {
    return <>{t(twoMonths ? 'spOfferReadoutPlainTwo' : 'spOfferReadoutPlainOne')}</>;
  }
  return <>{t(twoMonths ? 'spOfferReadoutTwo' : 'spOfferReadoutOne', { price: renewsText })}</>;
});

const PlanTile = memo(function PlanTile({
  plan,
  hasOffer,
  partnerDiscount,
  onPick,
}: {
  plan: PayPlanItem;
  hasOffer: boolean;
  partnerDiscount: PartnerDiscount | null;
  onPick: (id: string) => void;
}) {
  const t = useT();
  const discounted = !hasOffer && plan.months === 1 ? partnerDiscount : null;
  const isPromoDiscount = !hasOffer && !discounted && plan.promo_discount_pct > 0;
  const showBonusTag = !hasOffer && plan.bonus_tag != null;
  const shownPct = discounted
    ? discounted.discountPct
    : isPromoDiscount
      ? plan.promo_discount_pct
      : plan.savings_pct;
  const shownPrice = discounted ? discounted.discountedText : plan.price_text;
  const shownWas = discounted ? discounted.originalText : plan.list_price_text;
  const tileClass = ['sp-plan-tile', plan.selected && 'is-on', isPromoDiscount && 'is-promo']
    .filter(Boolean)
    .join(' ');
  const pctClass = isPromoDiscount
    ? 'sp-plan-tile__pct is-promo sp-tabular'
    : 'sp-plan-tile__pct sp-tabular';
  return (
    <button
      type="button"
      aria-pressed={plan.selected}
      data-plan={plan.id}
      onClick={() => onPick(plan.id)}
      className={tileClass}
    >
      <span className="sp-plan-tile__top">
        <span className="sp-plan-tile__name">{t(monthsPlanKey(plan.months))}</span>
        {shownPct > 0 && <span className={pctClass}>-{shownPct}%</span>}
      </span>
      <span className="sp-plan-tile__price-row">
        <span className="sp-plan-tile__price sp-tabular">{shownPrice}</span>
        {shownWas && <s className="sp-plan-tile__was sp-tabular">{shownWas}</s>}
      </span>
      <span className="sp-plan-tile__sub sp-tabular">
        {hasOffer ? (
          <OfferCaptionLeaf />
        ) : discounted ? (
          t('spPartnerChoiceDiscount', { pct: discounted.discountPct })
        ) : plan.per_month_text ? (
          `${plan.per_month_text}${t('spPerMonth')}`
        ) : (
          '\u00a0'
        )}
      </span>
      {showBonusTag && (
        <span className="sp-plan-tile__bonus" data-ui="star-plan-bonus-tag">
          <SparklesIcon size={11} />
          <span>{t('spPromoBonusTagChip')}</span>
        </span>
      )}
      <span className={plan.selected ? 'sp-plan-tile__check is-on' : 'sp-plan-tile__check'}>
        <CheckIcon size={12} />
      </span>
    </button>
  );
});

const CarryPreview = memo(function CarryPreview() {
  const t = useT();
  const preview = useSlice('pay.chooser', (c) => c?.shared_preview ?? null);
  if (!preview || preview.carry_days <= 0) return null;
  return (
    <div className="sp-carry">
      <span className="sp-carry__title">{t('spSharedCarryTitle')}</span>
      <span className="sp-carry__val sp-tabular">
        {t('spSharedCarryDays', { count: preview.carry_days })} · {passDate(preview.ends_at)}
      </span>
    </div>
  );
});

function sameSwitchSnap(a: ChooserSwitchSnap | null, b: ChooserSwitchSnap | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.tier === b.tier &&
    a.plan_id === b.plan_id &&
    a.method_id === b.method_id &&
    a.recurring === b.recurring &&
    a.is_gift === b.is_gift
  );
}

const SwitchRenewalNotice = memo(function SwitchRenewalNotice() {
  const t = useT();
  const renewal = useSlice('pay.subscription', (s) => s?.renewal ?? null);
  const chooser = useSlice(
    'pay.chooser',
    (c): ChooserSwitchSnap | null =>
      c
        ? {
            tier: c.tier,
            plan_id: c.plan_id,
            method_id: c.method_id,
            recurring: c.recurring,
            is_gift: c.receipt.is_gift,
          }
        : null,
    sameSwitchSnap,
  );
  const key = switchRenewalNoticeKey(renewal, chooser);
  if (!key || !renewal) return null;
  const plan = formatRenewalPlan(t, renewal.tier, renewal.plan_id, renewal.period_days);
  return (
    <div data-ui="star-switch-renew" className="sp-switch-note">
      {t(key, { plan })}
    </div>
  );
});

export const TermPanel = memo(function TermPanel() {
  const t = useT();
  const loading = useSlice('pay.plans', (p) => Boolean(p?.loading && !p.loaded));
  const hasError = useSlice('pay.plans', (p) => Boolean(p?.error && !p.loaded));
  const rawPlans = useSlice('pay.plans', (p) => p?.plans ?? EMPTY_RAW_PLANS);
  const plans = useSlice('pay.chooser', (c) => c?.plans ?? EMPTY_PLANS, samePlans);
  const chooser = useSlice('pay.chooser', (c) => c ?? null);
  const partner = useSlice('pay.partner', (p) => p ?? null);
  const hasOffer = chooser?.offer_id != null;
  const partnerDiscount = chooser
    ? computePartnerDiscount(rawPlans, { ...chooser, plan_id: 'm1' }, partner)
    : null;

  const onPick = useCallback((planId: string) => {
    void rpc('pay.pick_plan', { plan_id: planId }).catch(() => {});
  }, []);

  return (
    <StarPanel data-ui="star-term">
      <StarLabel>{t('spTerm')}</StarLabel>
      {hasError ? (
        <button
          type="button"
          className="sp-err-retry"
          onClick={() => void rpc('pay.refresh_plans').catch(() => {})}
        >
          {t('spLoadError')} · {t('spRetry')}
        </button>
      ) : (
        <div className={plans.length === 1 ? 'sp-plan-grid is-single' : 'sp-plan-grid'}>
          {loading &&
            plans.length === 0 &&
            [0, 1, 2].map((i) => <div key={i} className="sp-plan-skel" />)}
          {plans.map((plan) => (
            <PlanTile
              key={plan.id}
              plan={plan}
              hasOffer={hasOffer}
              partnerDiscount={partnerDiscount}
              onPick={onPick}
            />
          ))}
        </div>
      )}
      <CarryPreview />
      <SwitchRenewalNotice />
    </StarPanel>
  );
});
