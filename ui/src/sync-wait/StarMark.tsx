import { memo } from 'react';
import { useCapabilities, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { StarIcon } from '../ui';

export const StarMark = memo(function StarMark({ className = '' }: { className?: string }) {
  const t = useT();
  return (
    <span className={className ? `sw-star-mark ${className}` : 'sw-star-mark'}>
      <span aria-hidden="true">✦</span>
      {t('star')}
    </span>
  );
});

export const StarCta = memo(function StarCta({
  intent,
  onOpen,
  size = 'md',
}: {
  intent?: 'buy' | 'extend' | 'trial';
  onOpen?: () => void;
  size?: 'sm' | 'md';
}) {
  const t = useT();
  const caps = useCapabilities();
  const trialDays = useSlice('pay.subscription', (s) => (s?.trial?.available ? s.trial.days : 0));
  const wanted = intent ?? (trialDays > 0 ? 'trial' : 'buy');
  const label =
    wanted === 'extend'
      ? t('starCtaExtend')
      : wanted === 'trial' && trialDays > 0
        ? t('starCtaTrial', { count: trialDays })
        : t('starCtaGet');
  if (!caps.payments) return null;

  return (
    <button
      type="button"
      onClick={() => {
        onOpen?.();
        navigate('/star');
      }}
      className={size === 'sm' ? 'sw-star-cta is-sm' : 'sw-star-cta'}
    >
      <StarIcon size={size === 'sm' ? 11 : 13} filled />
      <span>{label}</span>
    </button>
  );
});
