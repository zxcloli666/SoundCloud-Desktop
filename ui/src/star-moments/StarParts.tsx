import { memo, type ReactNode, useEffect, useRef } from 'react';
import { useCapabilities, useSlice } from '../core';
import type { PayIntent, PayTenure, PayYearOffer } from '../core/gen/rpc';
import { type MessageKey, selectPluralKey, useLang, useT } from '../i18n';
import { openStar } from '../star';
import { CloseIcon, StarIcon } from '../ui';
import { formatPayText } from './payText';
import './StarMoments.css';
import './StarParts.css';

const INTENT_LABELS: Record<PayIntent, MessageKey> = {
  trial: 'starMomentTryFree',
  buy: 'starMomentGetStar',
  extend: 'starMomentExtend',
  gift: 'starMomentGift',
  invite: 'starMomentInvite',
  confirm: 'starConfirmPay',
};

const TIER_KEYS: ReadonlyArray<MessageKey> = [
  'starTenureTier0',
  'starTenureTier1',
  'starTenureTier2',
  'starTenureTier3',
];

export const StarMomentCard = memo(function StarMomentCard({
  children,
  onClose,
}: {
  children: ReactNode;
  onClose: () => void;
}) {
  const t = useT();
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const root = document.documentElement;
    const sync = () => {
      const h = Math.ceil(el.offsetHeight);
      root.style.setProperty('--moment-card-height', h > 0 ? `${h + 10}px` : '0px');
    };
    sync();
    const ro = new ResizeObserver(sync);
    ro.observe(el);
    return () => {
      ro.disconnect();
      root.style.removeProperty('--moment-card-height');
    };
  }, []);

  return (
    <div ref={ref} className="sm-float">
      <div className="sm-card">
        <span className="sm-card__rim" aria-hidden="true" />
        <button type="button" className="sm-card__close" aria-label={t('close')} onClick={onClose}>
          <CloseIcon size={14} />
        </button>
        <div className="sm-card__body">{children}</div>
      </div>
    </div>
  );
});

export const DayCells = memo(function DayCells({ total, left }: { total: number; left: number }) {
  return (
    <div className="sm-cells">
      {Array.from({ length: total }, (_, i) => (
        <span key={i} className={i < left ? 'sm-cell is-lit' : 'sm-cell'} />
      ))}
    </div>
  );
});

export const StarTierBadge = memo(function StarTierBadge({ tier }: { tier: number }) {
  return (
    <span className={`sm-tier sm-tier--${Math.min(3, Math.max(0, tier))}`}>
      <StarIcon size={16} filled={tier > 0} />
    </span>
  );
});

export const LostStreak = memo(function LostStreak({ tenure }: { tenure: PayTenure }) {
  const t = useT();
  const lang = useLang();
  const monthsKey = selectPluralKey(
    lang,
    tenure.months,
    'starTenureMonthsOne',
    'starTenureMonthsFew',
    'starTenureMonths',
  );
  return (
    <div className="sm-streak">
      <div className="sm-streak__row">
        <span className="sm-streak__months">{t(monthsKey, { count: tenure.months })}</span>
        <span className="sm-streak__lost">{t('starMomentStreakLost')}</span>
      </div>
      <div className="sm-streak__track">
        <StarTierBadge tier={tenure.tier} />
        <span className="sm-streak__dash" aria-hidden="true" />
        <StarTierBadge tier={0} />
      </div>
    </div>
  );
});

export function tierLabelKey(tier: number): MessageKey {
  return TIER_KEYS[Math.min(TIER_KEYS.length - 1, Math.max(0, tier))] ?? 'starTenureTier0';
}

export const StarCta = memo(function StarCta({
  intent,
  label,
  onOpen,
  size = 'md',
}: {
  intent?: PayIntent;
  label?: string;
  onOpen?: () => void;
  size?: 'sm' | 'md';
}) {
  const t = useT();
  const caps = useCapabilities();
  const trialAvailable = useSlice('pay.subscription', (s) => s?.trial?.available ?? false);
  const trialDays = useSlice('pay.subscription', (s) => s?.trial?.days ?? 3);
  const wanted: PayIntent = intent ?? (trialAvailable ? 'trial' : 'buy');
  const text = label || t(INTENT_LABELS[wanted], { count: trialDays });
  if (!caps.payments) return null;

  return (
    <button
      type="button"
      className={size === 'sm' ? 'sm-cta sm-cta--sm' : 'sm-cta'}
      onClick={() => {
        onOpen?.();
        openStar({ intent: wanted });
      }}
    >
      <StarIcon size={size === 'sm' ? 11 : 13} filled />
      <span>{text}</span>
    </button>
  );
});

export const YearCta = memo(function YearCta({
  offer,
  onOpen,
  size = 'md',
}: {
  offer: PayYearOffer | null | undefined;
  onOpen?: () => void;
  size?: 'sm' | 'md';
}) {
  const t = useT();
  const caps = useCapabilities();
  if (!offer || !caps.payments) return null;

  return (
    <button
      type="button"
      className={size === 'sm' ? 'sm-year sm-year--sm' : 'sm-year'}
      onClick={() => {
        onOpen?.();
        openStar({ intent: 'extend', plan: offer.plan_id });
      }}
    >
      <span>{formatPayText(offer.label, t)}</span>
      <span className="sm-year__pct">-{offer.percent}%</span>
      <span className="sm-year__saved">{formatPayText(offer.saved, t)}</span>
    </button>
  );
});
