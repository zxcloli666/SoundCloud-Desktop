import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { PayPlanItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CheckIcon } from '../ui';
import { monthsPlanKey, passDate } from './format';
import { StarLabel, StarPanel } from './StarPrimitives';

const EMPTY_PLANS: PayPlanItem[] = [];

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
      x.selected !== y.selected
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
  onPick,
}: {
  plan: PayPlanItem;
  hasOffer: boolean;
  onPick: (id: string) => void;
}) {
  const t = useT();
  return (
    <button
      type="button"
      aria-pressed={plan.selected}
      data-plan={plan.id}
      onClick={() => onPick(plan.id)}
      className={plan.selected ? 'sp-plan-tile is-on' : 'sp-plan-tile'}
    >
      <span className="sp-plan-tile__top">
        <span className="sp-plan-tile__name">{t(monthsPlanKey(plan.months))}</span>
        {plan.savings_pct > 0 && (
          <span className="sp-plan-tile__pct sp-tabular">−{plan.savings_pct}%</span>
        )}
      </span>
      <span className="sp-plan-tile__price-row">
        <span className="sp-plan-tile__price sp-tabular">{plan.price_text}</span>
        {plan.list_price_text && (
          <s className="sp-plan-tile__was sp-tabular">{plan.list_price_text}</s>
        )}
      </span>
      <span className="sp-plan-tile__sub sp-tabular">
        {hasOffer ? (
          <OfferCaptionLeaf />
        ) : plan.per_month_text ? (
          `${plan.per_month_text}${t('spPerMonth')}`
        ) : (
          '\u00a0'
        )}
      </span>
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

export const TermPanel = memo(function TermPanel() {
  const t = useT();
  const loading = useSlice('pay.plans', (p) => Boolean(p?.loading && !p.loaded));
  const hasError = useSlice('pay.plans', (p) => Boolean(p?.error && !p.loaded));
  const plans = useSlice('pay.chooser', (c) => c?.plans ?? EMPTY_PLANS, samePlans);
  const hasOffer = useSlice('pay.chooser', (c) => c?.offer_id != null);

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
            <PlanTile key={plan.id} plan={plan} hasOffer={hasOffer} onPick={onPick} />
          ))}
        </div>
      )}
      <CarryPreview />
    </StarPanel>
  );
});
