import type { PayMethodId, PayRenewal, PayTierId } from '../core/gen/rpc';
import type { MessageKey } from '../i18n';
import { tierLabelKey } from './format';

type Translator = (key: MessageKey, vars?: Record<string, string | number>) => string;

export function monthsFromPlan(
  planId: string | null | undefined,
  periodDays: number | null | undefined,
): number {
  if (planId === 'm12') return 12;
  if (planId === 'm3') return 3;
  if (planId === 'm1') return 1;
  if (periodDays != null && periodDays > 0) {
    if (periodDays >= 330) return 12;
    if (periodDays >= 75) return 3;
    return 1;
  }
  return 1;
}

export function planIdFromRenewal(renewal: PayRenewal): string {
  if (renewal.plan_id) return renewal.plan_id;
  const months = monthsFromPlan(null, renewal.period_days);
  if (months >= 12) return 'm12';
  if (months >= 3) return 'm3';
  return 'm1';
}

export function formatRenewalCadence(t: Translator, periodDays: number): string {
  if (periodDays >= 330) return t('spRenewEveryYear');
  if (periodDays >= 75 && periodDays <= 105) return t('spRenewEveryQuarter');
  if (periodDays >= 25 && periodDays <= 35) return t('spRenewEveryMonth');
  return t('spRenewEvery', { count: periodDays });
}

export function formatRenewalPlan(
  t: Translator,
  tier: PayTierId | null | undefined,
  planId: string | null | undefined,
  periodDays: number | null | undefined,
): string {
  const months = monthsFromPlan(planId, periodDays);
  return `${t(tierLabelKey(tier ?? 'solo'))} · ${t('spPeriodMonths', { count: months })}`;
}

export type ChooserSwitchSnap = {
  tier: PayTierId;
  plan_id: string | null;
  method_id: PayMethodId | null;
  recurring: boolean;
  is_gift: boolean;
};

export function switchRenewalNoticeKey(
  renewal: PayRenewal | null | undefined,
  chooser: ChooserSwitchSnap | null | undefined,
): 'spSwitchAutoRenewCancel' | 'spSwitchAutoRenewReplace' | null {
  if (!renewal || !chooser || chooser.is_gift) return null;
  const currentTier = renewal.tier ?? 'solo';
  const tierChanged = chooser.tier !== currentTier;
  const currentPlan = planIdFromRenewal(renewal);
  const planChanged = chooser.plan_id != null && chooser.plan_id !== currentPlan;
  const methodChanged = chooser.method_id != null && chooser.method_id !== renewal.method;
  if (tierChanged) {
    return chooser.recurring ? 'spSwitchAutoRenewReplace' : 'spSwitchAutoRenewCancel';
  }
  if (chooser.recurring && (planChanged || methodChanged)) {
    return 'spSwitchAutoRenewReplace';
  }
  return null;
}
