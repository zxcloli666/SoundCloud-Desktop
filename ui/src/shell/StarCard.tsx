import { memo } from 'react';
import { useSlice } from '../core';
import type { PayOfferView, PayStarStatus, PayText } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { OfferBar, OfferTimer, openStar } from '../star';
import { formatPayText } from '../star-moments/payText';
import { RefreshIcon, StarIcon } from '../ui';
import './StarCard.css';

type Tone = 'calm' | 'warn' | 'bad';
const SOON_DAYS = 7;

type StarCardSnap = {
  status: PayStarStatus | null;
  line: PayText | null;
};

function sameSnap(a: StarCardSnap, b: StarCardSnap): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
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

function sameOffer(a: PayOfferView | null, b: PayOfferView | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.id === b.id && a.ends_at === b.ends_at && a.window_secs === b.window_secs;
}

export const StarCard = memo(function StarCard({ collapsed }: { collapsed: boolean }) {
  const t = useT();
  const snap = useSlice(
    'pay.subscription',
    (s): StarCardSnap => ({
      status: s?.status ?? null,
      line: s?.line ?? null,
    }),
    sameSnap,
  );
  const personal = useSlice('pay.offer', (o) => o?.offer ?? null, sameOffer);

  const status = snap.status;
  const line = snap.line ? formatPayText(snap.line, t) : null;
  const tone = toneOf(status);
  const ending = status?.kind === 'ends' && status.level !== 'calm' ? status : null;
  const charging = status?.kind === 'renews' && status.soon ? status : null;
  const extendIntent = ending?.can_extend ? (ending.trial ? 'buy' : 'extend') : null;
  const deal = personal?.ends_at != null && !ending && !charging ? personal : null;

  const open = () => {
    if (deal) openStar({ intent: 'buy', plan: deal.plan_id, offerId: deal.id });
    else if (extendIntent) openStar({ intent: extendIntent });
    else openStar();
  };

  if (collapsed) {
    const title = deal
      ? `${t('starTitle')} · ${formatPayText(deal.short, t)}`
      : line
        ? `${t('starTitle')} · ${line}`
        : t('starTitle');
    return (
      <ProfileScope id="star-sidebar-card">
        <button
          type="button"
          data-ui="star-card"
          data-tone={tone}
          className="sh-star-card is-collapsed"
          title={title}
          onClick={open}
        >
          <span className="sh-star-card__icon">
            <StarIcon size={16} filled />
          </span>
          {deal && <span className="sh-star-card__dot" aria-hidden="true" />}
          {(ending || charging) && (
            <span className={`sh-star-card__pill is-${tone}`}>
              {ending ? ending.days : <RefreshIcon size={9} />}
            </span>
          )}
        </button>
      </ProfileScope>
    );
  }

  return (
    <ProfileScope id="star-sidebar-card">
      <button
        type="button"
        data-ui="star-card"
        data-tone={tone}
        className="sh-star-card"
        onClick={open}
      >
        <div className="sh-star-card__stack">
          <div className="sh-star-card__top">
            <span className="sh-star-card__icon">
              <StarIcon size={16} filled />
            </span>
            <span className="sh-star-card__copy">
              <span className="sh-star-card__title">{t('starTitle')}</span>
              <span className="sh-star-card__sub">
                {deal ? formatPayText(deal.short, t) : (line ?? t('starGetIt'))}
              </span>
              {deal && (
                <span className="sh-star-card__meta">
                  <OfferTimer endsAt={deal.ends_at} />
                </span>
              )}
              {charging && (
                <span className="sh-star-card__meta">
                  {charging.trial_until
                    ? `↻ ${t('spStarInDays', { count: charging.days })} · ${charging.charge}`
                    : t('spStarInDays', { count: charging.days })}
                </span>
              )}
            </span>
          </div>
          {deal && <OfferBar endsAt={deal.ends_at} windowSecs={deal.window_secs} />}
          {ending && (
            <span className="sh-star-card__track">
              <span
                className={`sh-star-card__fill is-${tone}`}
                style={{ width: `${Math.min(100, Math.max(4, (ending.days / SOON_DAYS) * 100))}%` }}
              />
            </span>
          )}
          {extendIntent && ending?.level === 'urgent' && (
            <span className="sh-star-card__cta">
              <StarIcon size={10} filled />
              {t(extendIntent === 'buy' ? 'starMomentGetStar' : 'starMomentExtend')}
            </span>
          )}
        </div>
      </button>
    </ProfileScope>
  );
});
