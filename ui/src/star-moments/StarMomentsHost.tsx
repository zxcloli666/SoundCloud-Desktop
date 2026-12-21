import { memo, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import type { PayMoment } from '../core/gen/rpc';
import { selectPluralKey, useLang, useT } from '../i18n';
import { navigate, usePathname } from '../router';
import { OfferBar, OfferHeadline, OfferRenews, OfferTimer, openStar } from '../star';
import {
  AudioLinesIcon,
  ChevronRightIcon,
  Modal,
  MusicNoteIcon,
  RefreshIcon,
  StarIcon,
} from '../ui';
import { formatPayText } from './payText';
import {
  DayCells,
  LostStreak,
  StarCta,
  StarMomentCard,
  StarTierBadge,
  tierLabelKey,
  YearCta,
} from './StarParts';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const MomentBody = memo(function MomentBody({ moment }: { moment: PayMoment }) {
  const t = useT();
  const lang = useLang();
  const dismiss = (key: string) => void rpc('pay.moment_dismiss', { key }).catch(() => {});

  if (moment.kind === 'expiry') {
    const ratio = moment.cells > 0 ? moment.days / moment.cells : 0;
    return (
      <StarMomentCard onClose={() => dismiss(moment.key)}>
        <div className="sm-head">
          <div className="sm-fading" style={{ opacity: 0.35 + ratio * 0.65 }}>
            <StarIcon size={24} filled />
          </div>
          <div className="sm-meta">
            <div className="sm-eyebrow">{moment.trial ? t('starMomentExpiryTrial') : 'STAR'}</div>
            <div className="sm-title">{formatPayText(moment.left, t)}</div>
            <div className="sm-sub">
              {t('starUntil')} {moment.until}
            </div>
          </div>
        </div>
        <DayCells total={moment.cells} left={moment.days} />
        {moment.streak && <LostStreak tenure={moment.streak} />}
        <div className="sm-actions">
          <StarCta
            intent={moment.cta.intent}
            label={formatPayText(moment.cta.label, t)}
            onOpen={() => dismiss(moment.key)}
          />
          <YearCta offer={moment.year} size="sm" onOpen={() => dismiss(moment.key)} />
        </div>
      </StarMomentCard>
    );
  }

  if (moment.kind === 'charge') {
    const close = () => dismiss(moment.key);
    return (
      <StarMomentCard onClose={close}>
        <div className="sm-head">
          <div className="sm-orb">
            <RefreshIcon size={20} />
          </div>
          <div className="sm-meta">
            <div className="sm-eyebrow">
              {moment.trial ? t('starMomentExpiryTrial') : t('starAutoRenew')}
            </div>
            <div className="sm-title">{moment.charge}</div>
            <div className="sm-sub">
              {moment.date} · {t('starInDays', { count: moment.days })}
            </div>
          </div>
        </div>
        <DayCells total={moment.cells} left={moment.days} />
        <div className="sm-actions sm-actions--between">
          <button
            type="button"
            className="sm-ghost"
            onClick={() => {
              close();
              openStar();
            }}
          >
            {t('starMomentChargeOff')}
          </button>
          <button type="button" className="sm-cta sm-cta--sm" onClick={close}>
            {formatPayText(moment.keep_label, t)}
          </button>
        </div>
      </StarMomentCard>
    );
  }

  if (moment.kind === 'offer') {
    const { offer } = moment;
    return (
      <StarMomentCard
        onClose={() => void rpc('pay.offer_dismiss', { id: offer.id }).catch(() => {})}
      >
        <div data-ui="offer-moment" className="sm-offer">
          {offer.proof && (
            <div className="sm-eyebrow sm-eyebrow--accent">{formatPayText(offer.proof, t)}</div>
          )}
          <div className="sm-title">
            <OfferHeadline offer={offer} size="md" />
          </div>
          {offer.renews && (
            <div className="sm-sub">
              <OfferRenews offer={offer} />
            </div>
          )}
        </div>
        <OfferBar
          endsAt={offer.ends_at}
          windowSecs={offer.window_secs}
          className="sm-bar"
          fillClassName="sm-bar__fill"
        />
        <div className="sm-actions sm-actions--between">
          <OfferTimer
            endsAt={offer.ends_at}
            fallback={formatPayText(offer.left, t) || formatPayText(offer.deadline, t)}
            className="sm-sub"
          />
          <button
            type="button"
            className="sm-cta sm-cta--sm"
            onClick={() => {
              void rpc('pay.offer_take', { id: offer.id }).catch(() => {});
              openStar({ intent: 'buy', plan: offer.plan_id, offerId: offer.id });
            }}
          >
            <StarIcon size={12} filled />
            <span>{formatPayText(offer.take, t)}</span>
          </button>
        </div>
      </StarMomentCard>
    );
  }

  if (moment.kind === 'tenure') {
    const monthsKey = selectPluralKey(
      lang,
      moment.tenure.months,
      'starTenureMonthsOne',
      'starTenureMonthsFew',
      'starTenureMonths',
    );
    return (
      <StarMomentCard onClose={() => dismiss(moment.key)}>
        <div className="sm-head">
          <div className="sm-tenure-ring">
            <StarTierBadge tier={moment.tenure.tier} />
          </div>
          <div className="sm-meta">
            <div className="sm-eyebrow">{t('starTenureReached')}</div>
            <div className="sm-title">{t(tierLabelKey(moment.tenure.tier))}</div>
            <div className="sm-sub">{t(monthsKey, { count: moment.tenure.months })}</div>
          </div>
        </div>
      </StarMomentCard>
    );
  }

  return (
    <StarMomentCard onClose={() => dismiss(moment.key)}>
      <div className="sm-head">
        <span className="sm-recap-year">{moment.year}</span>
        <div className="sm-meta">
          <div className="sm-eyebrow sm-eyebrow--accent">
            {t('recapTitle', { year: moment.year })}
          </div>
          <div className="sm-recap-copy">{t('recapReady')}</div>
        </div>
      </div>
      <div className="sm-actions">
        <button
          type="button"
          className="sm-cta sm-cta--sm"
          onClick={() => {
            dismiss(moment.key);
            navigate('/recap');
          }}
        >
          <span>{t('recapOpen')}</span>
          <ChevronRightIcon size={13} />
        </button>
      </div>
    </StarMomentCard>
  );
});

const LANE_ICONS = [AudioLinesIcon, MusicNoteIcon, RefreshIcon] as const;

const WinbackSheet = memo(function WinbackSheet() {
  const t = useT();
  const winback = useSlice('pay.winback', (w) => w);
  if (!winback?.open) return null;
  const close = () => void rpc('pay.moment_dismiss', { key: winback.key }).catch(() => {});

  return (
    <Modal open title={formatPayText(winback.title, t)} closeLabel={t('close')} onClose={close}>
      <div className="sm-winback">
        <div className="sm-winback__date">{winback.date}</div>
        <div className="sm-lanes">
          {winback.lanes.map((lane, i) => {
            const Icon = LANE_ICONS[i % LANE_ICONS.length] ?? AudioLinesIcon;
            return (
              <div key={i} className="sm-lane">
                <span className="sm-lane__icon">
                  <Icon size={14} />
                </span>
                <div className="sm-lane__bars">
                  <div className="sm-lane__row">
                    <span className="sm-lane__track">
                      <span
                        className="sm-lane__fill is-lit"
                        style={{ width: `${lane.star_share * 100}%` }}
                      />
                    </span>
                    <span className="sm-lane__lbl is-lit">{formatPayText(lane.star, t)}</span>
                  </div>
                  <div className="sm-lane__row">
                    <span className="sm-lane__track">
                      <span
                        className="sm-lane__fill"
                        style={{ width: `${lane.free_share * 100}%` }}
                      />
                    </span>
                    <span className="sm-lane__lbl">{formatPayText(lane.free, t)}</span>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
        <div className="sm-winback__acts">
          {winback.cta && (
            <StarCta
              intent={winback.cta.intent}
              label={formatPayText(winback.cta.label, t)}
              onOpen={close}
            />
          )}
          <YearCta offer={winback.year} onOpen={close} />
          <button type="button" className="sm-later" onClick={close}>
            {formatPayText(winback.later, t) || t('starMomentLater')}
          </button>
        </div>
      </div>
    </Modal>
  );
});

export const StarMomentsHost = memo(function StarMomentsHost() {
  const loggedIn = useSlice('auth.session', (s) => s?.logged_in ?? false);
  const moment = useSlice('pay.moment', (m) => m?.moment ?? null);
  const pathname = usePathname();

  useEffect(() => {
    if (!loggedIn) return;
    const minutes = -new Date().getTimezoneOffset();
    void rpc('pay.set_tz_offset', { minutes }).catch(() => {});
  }, [loggedIn]);

  if (!loggedIn) return null;
  const visible =
    moment &&
    !pathname.startsWith('/star') &&
    !(moment.kind === 'recap' && pathname.startsWith('/recap'));

  return (
    <>
      {visible && createPortal(<MomentBody moment={moment} />, portalRoot())}
      <WinbackSheet />
    </>
  );
});
