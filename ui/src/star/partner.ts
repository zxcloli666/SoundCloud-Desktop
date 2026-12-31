import type {
  PartnerAttributionView,
  PartnerBonusView,
  PayChooserView,
  PayCurrency,
  PayPlan,
} from '../core/gen/rpc';
import type { MessageKey } from '../i18n';

const PARTNER_SLUG_RE = /^[a-zA-Z0-9_-]{3,32}$/;

export interface PartnerDiscount {
  originalText: string;
  discountedText: string;
  discountPct: number;
}

export function parsePartnerSlug(raw: string): string | null {
  const trimmed = raw.trim();
  if (!PARTNER_SLUG_RE.test(trimmed)) return null;
  const upper = trimmed.toUpperCase();
  if (upper.startsWith('STAR-') || upper.startsWith('JOIN-')) return null;
  return trimmed.toLowerCase();
}

export function isPlainPartnerDraft(raw: string): boolean {
  const trimmed = raw.trim();
  if (!trimmed) return false;
  const upper = trimmed.toUpperCase();
  if (upper.startsWith('STAR-') || upper.startsWith('JOIN-')) return false;
  if (trimmed.includes('_') || trimmed.includes('-')) return true;
  if (trimmed.length > 16) return true;
  return false;
}

export function partnerErrorKey(code: string | null | undefined): MessageKey {
  if (!code) return 'spPartnerErrGeneric';
  if (code === 'partner_link_not_found' || code === 'invalid_slug' || code === 'bad_slug') {
    return 'spPartnerErrNotFound';
  }
  if (code === 'partner_self_ref') return 'spPartnerErrSelf';
  if (code === 'partner_already_converted') return 'spPartnerErrUsed';
  if (code === 'partner_ineligible' || code.startsWith('partner_ineligible_')) {
    return 'spPartnerErrIneligible';
  }
  return 'spPartnerErrGeneric';
}

export function activePartnerAttribution(
  partner: PartnerBonusView | null | undefined,
  opts: {
    offerId?: string | null;
    hasRefBonus?: boolean;
    isGift?: boolean;
    continueUntil?: number | null;
  },
): PartnerAttributionView | null {
  if (!partner || partner.status !== 'attached' || !partner.attribution) return null;
  if (opts.offerId || opts.hasRefBonus || opts.isGift || opts.continueUntil != null) return null;
  return partner.attribution;
}

export function chargeAmount(amount: number, currency: PayCurrency): string {
  if (currency === 'USD') {
    const neg = amount < 0 ? '-' : '';
    const abs = Math.abs(amount);
    const whole = Math.floor(abs / 100);
    const cents = String(abs % 100).padStart(2, '0');
    return `${neg}$${whole}.${cents}`;
  }
  if (currency === 'XTR') {
    return `${amount} ★`;
  }
  return `${amount} ₽`;
}

export function computePartnerDiscount(
  plans: readonly PayPlan[],
  chooser:
    | (Pick<
        PayChooserView,
        'tier' | 'plan_id' | 'currency' | 'offer_id' | 'ref_bonus' | 'continue_until' | 'receipt'
      > &
        Partial<Pick<PayChooserView, 'plans' | 'recurring' | 'promo'>>)
    | null
    | undefined,
  partner: PartnerBonusView | null | undefined,
): PartnerDiscount | null {
  if (!chooser) return null;
  const attr = activePartnerAttribution(partner, {
    offerId: chooser.offer_id,
    hasRefBonus: chooser.ref_bonus != null,
    isGift: chooser.receipt.is_gift,
    continueUntil: chooser.continue_until,
  });
  if (!attr || attr.choice !== 'discount' || attr.discount_pct <= 0) return null;
  if (chooser.tier !== 'solo') return null;
  const isFirstMonth =
    chooser.plan_id === 'm1' || (chooser.plan_id == null && chooser.receipt.months === 1);
  if (!isFirstMonth) return null;

  const plan = plans.find((p) => p.id === 'm1') ?? plans.find((p) => p.months === 1);
  if (!plan) return null;

  const listPrice = plan.list_price ?? plan.price;
  const [base, promoCurrent, shown]: [number, number, PayCurrency] =
    chooser.currency === 'USD'
      ? [listPrice.USD, plan.price.USD, 'USD']
      : chooser.currency === 'XTR' && plan.price.XTR != null
        ? [listPrice.XTR ?? plan.price.XTR, plan.price.XTR, 'XTR']
        : [listPrice.RUB, plan.price.RUB, 'RUB'];
  if (base <= 0) return null;

  const chooserPlan = chooser.plans?.find((p) => p.id === plan.id);
  const promoActiveOnPlan = chooserPlan
    ? chooserPlan.promo_discount_pct > 0
    : plan.promo_discount_pct > 0 &&
      !(chooser.recurring && chooser.promo && !chooser.promo.applies_to_recurring);
  const current = promoActiveOnPlan ? promoCurrent : base;

  const discounted = Math.round((base * (100 - attr.discount_pct)) / 100);
  if (discounted >= current) return null;
  return {
    originalText: chargeAmount(base, shown),
    discountedText: chargeAmount(discounted, shown),
    discountPct: attr.discount_pct,
  };
}
