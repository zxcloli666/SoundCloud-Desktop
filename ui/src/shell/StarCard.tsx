import { memo } from 'react';
import { useSlice } from '../core';
import type { PayStarStatus } from '../core/gen/rpc';
import { formatShortDate, useLang, useT } from '../i18n';
import { navigate } from '../router';
import { StarIcon } from '../ui';
import './StarCard.css';

type Tone = 'calm' | 'warn' | 'bad';

type StarView = {
  premium: boolean;
  until: number;
  status: PayStarStatus | null;
};

function sameStar(a: StarView, b: StarView): boolean {
  return (
    a.premium === b.premium &&
    a.until === b.until &&
    a.status?.kind === b.status?.kind &&
    (a.status?.kind === 'ends' && b.status?.kind === 'ends'
      ? a.status.days === b.status.days && a.status.level === b.status.level
      : true)
  );
}

function toneOf(status: PayStarStatus | null): Tone {
  if (!status) return 'calm';
  if (status.kind === 'relink' || status.kind === 'confirm') return 'warn';
  if (status.kind === 'renews') return status.soon ? 'warn' : 'calm';
  if (status.kind === 'ends') {
    if (status.level === 'urgent') return 'bad';
    if (status.level === 'soon') return 'warn';
  }
  return 'calm';
}

export const StarCard = memo(function StarCard({ collapsed }: { collapsed: boolean }) {
  const t = useT();
  const lang = useLang();
  const star = useSlice(
    'pay.subscription',
    (s): StarView => ({
      premium: s?.premium ?? false,
      until: s?.premium_until ?? 0,
      status: s?.status ?? null,
    }),
    sameStar,
  );
  const hasOffer = useSlice('pay.offer', (o) => Boolean(o?.offer));

  const tone = toneOf(star.status);
  let sub = t('starGetIt');
  if (star.status?.kind === 'relink') sub = t('starRelink');
  else if (star.status?.kind === 'confirm') sub = t('starConfirm');
  else if (star.status?.kind === 'ends') {
    sub = t('starDaysShort', { days: star.status.days });
  } else if (star.premium && star.until > 0) {
    sub = t('starActiveUntil', { date: formatShortDate(lang, star.until) });
  }

  return (
    <button
      type="button"
      data-ui="star-card"
      data-tone={tone}
      className={collapsed ? 'sh-star-card is-collapsed' : 'sh-star-card'}
      title={collapsed ? `${t('starTitle')} - ${sub}` : undefined}
      onClick={() => navigate('/star')}
    >
      <span className="sh-star-card__icon">
        <StarIcon size={16} filled />
      </span>
      {!collapsed && (
        <span className="sh-star-card__copy">
          <span className="sh-star-card__title">{t('starTitle')}</span>
          <span className="sh-star-card__sub">{sub}</span>
        </span>
      )}
      {collapsed && hasOffer && <span className="sh-star-card__dot" aria-hidden="true" />}
    </button>
  );
});
