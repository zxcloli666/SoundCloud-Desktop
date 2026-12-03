import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { formatShortDate, useLang, useT } from '../i18n';
import { Button, Meter, StarIcon } from '../ui';
import './MenuStar.css';

type StarSummary = {
  premium: boolean;
  until: number;
  periodDays: number;
  issue: 'relink' | 'confirm' | null;
  trialDays: number | null;
};

function sameStar(a: StarSummary, b: StarSummary): boolean {
  return (
    a.premium === b.premium &&
    a.until === b.until &&
    a.periodDays === b.periodDays &&
    a.issue === b.issue &&
    a.trialDays === b.trialDays
  );
}

export const MenuStar = memo(function MenuStar() {
  const lang = useLang();
  const t = useT();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? true);
  const star = useSlice(
    'pay.subscription',
    (s): StarSummary => {
      const kind = s?.status?.kind;
      const issue = kind === 'relink' ? 'relink' : kind === 'confirm' ? 'confirm' : null;
      const trialDays = s?.trial?.available ? s.trial.days : null;
      return {
        premium: s?.premium ?? false,
        until: s?.premium_until ?? 0,
        periodDays: s?.renewal?.period_days ?? 30,
        issue,
        trialDays,
      };
    },
    sameStar,
  );

  if (!loggedIn) return null;

  const openStar = () => {
    void rpc('pay.open', { intent: null, plan: null, offer_id: null }).catch(() => {});
    void rpc('tray.show_window').catch(() => {});
    void rpc('tray.hide_menu').catch(() => {});
  };

  if (!star.premium) {
    return (
      <>
        <div className="tm-sep" />
        <div className="tm-star-free" data-ui="tray-menu-star" data-state="free">
          <span className="tm-star-free-left">
            <span className="tm-star-icon-muted">
              <StarIcon size={13} filled={false} />
            </span>
            <span>{t('freePlan')}</span>
          </span>
          <Button variant="star" size="sm" pill data-menu-focus="1" onClick={openStar}>
            {star.trialDays ? t('trialDays', { days: star.trialDays }) : t('star')}
          </Button>
        </div>
      </>
    );
  }

  const nowMs = Date.now();
  const diffMs = star.until > 0 ? star.until * 1000 - nowMs : 0;
  const daysLeft = star.until > 0 ? Math.max(0, Math.ceil(diffMs / 86_400_000)) : 0;
  const period = Math.max(1, star.periodDays);
  const ratio = star.until > 0 ? Math.max(0.06, Math.min(1, daysLeft / period)) : 1;
  const urgent = star.issue !== null || (star.until > 0 && daysLeft <= 3);
  const subtitle =
    star.issue === 'relink'
      ? t('starRelink')
      : star.issue === 'confirm'
        ? t('starConfirm')
        : star.until > 0
          ? t('starActiveUntil', { date: formatShortDate(lang, star.until) })
          : t('star');

  return (
    <>
      <div className="tm-sep" />
      <button
        type="button"
        className="tm-metric tm-metric-btn is-clickable"
        data-ui="tray-menu-star"
        data-state={urgent ? 'urgent' : 'active'}
        data-menu-focus="1"
        onClick={openStar}
      >
        <div className="tm-metric-head">
          <span className="tm-metric-name">
            <span className={urgent ? 'tm-star-icon is-urgent' : 'tm-star-icon'}>
              <StarIcon size={13} filled />
            </span>
            <span className="tm-truncate">{subtitle}</span>
          </span>
          {star.until > 0 && (
            <span className={urgent ? 'tm-metric-val is-urgent' : 'tm-metric-val'}>
              {t('starDaysShort', { days: daysLeft })}
            </span>
          )}
        </div>
        <Meter value={ratio} tone={urgent ? 'danger' : 'star'} label={t('star')} />
      </button>
    </>
  );
});
