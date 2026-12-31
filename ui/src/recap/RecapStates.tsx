import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useVisibleInterval } from '../core';
import type { RecapWindowStatus } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { navigate } from '../router';
import {
  Button,
  Empty,
  HourglassIcon,
  RefreshIcon,
  Skeleton,
  SparklesIcon,
  UserIcon,
  WaveIcon,
} from '../ui';

function formatRemaining(ms: number, lang: string): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const days = Math.floor(totalSec / 86_400);
  const hours = Math.floor((totalSec % 86_400) / 3_600);
  const mins = Math.floor((totalSec % 3_600) / 60);
  const secs = totalSec % 60;
  if (days > 0) {
    const h = hours.toString().padStart(2, '0');
    const m = mins.toString().padStart(2, '0');
    if (lang === 'ru') return `${days} д ${h} ч ${m} м`;
    if (lang === 'uk') return `${days} д ${h} год ${m} хв`;
    if (lang === 'de') return `${days} T. ${h} Std. ${m} Min.`;
    if (lang === 'ar') return `${days} ي ${h} س ${m} د`;
    if (lang === 'fr') return `${days} j ${h} h ${m} min`;
    if (lang === 'tr') return `${days} g ${h} sa ${m} dk`;
    if (lang === 'ko') return `${days}일 ${h}시간 ${m}분`;
    if (lang === 'zh') return `${days}天 ${h}小时 ${m}分`;
    return `${days}d ${h}h ${m}m`;
  }
  return `${hours.toString().padStart(2, '0')}:${mins.toString().padStart(2, '0')}:${secs
    .toString()
    .padStart(2, '0')}`;
}

export const ClosedWindowPoster = memo(function ClosedWindowPoster({
  windowStatus,
}: {
  windowStatus: RecapWindowStatus | null;
}) {
  const t = useT();
  const lang = useLang();

  const serverMs = windowStatus ? Date.parse(windowStatus.server_time) : Number.NaN;
  const opensMs = windowStatus ? Date.parse(windowStatus.opens_at) : Number.NaN;
  const initialLeft =
    !Number.isNaN(serverMs) && !Number.isNaN(opensMs) ? Math.max(0, opensMs - serverMs) : null;
  const [remaining, setRemaining] = useState(initialLeft);
  const deadline = useRef<number | null>(null);
  useEffect(() => {
    deadline.current = initialLeft !== null && initialLeft > 0 ? Date.now() + initialLeft : null;
    setRemaining(initialLeft);
  }, [initialLeft]);
  useVisibleInterval(
    remaining !== null && remaining > 0,
    () => {
      if (deadline.current === null) return;
      const left = Math.max(0, deadline.current - Date.now());
      setRemaining(left);
      if (left === 0) {
        deadline.current = null;
        void rpc('recap.status', null).catch(() => {});
      }
    },
    1000,
  );

  const targetYear = !Number.isNaN(opensMs)
    ? new Date(opensMs).getUTCFullYear()
    : new Date().getUTCFullYear();

  return (
    <div className="rc-state-card" data-ui="recap-closed">
      <div className="rc-state-card__badge">
        <HourglassIcon size={18} />
        <span>{targetYear}</span>
      </div>
      <h1 className="rc-state-card__title">{t('recapClosedTitle', { year: targetYear })}</h1>
      <p className="rc-state-card__sub">{t('recapClosedSub')}</p>
      {remaining !== null && (
        <div className="rc-countdown">
          <span className="rc-countdown__value">
            {remaining > 0
              ? t('recapOpensIn', { countdown: formatRemaining(remaining, lang) })
              : t('recapOpensSoon')}
          </span>
        </div>
      )}
      <div className="rc-state-card__actions">
        <Button variant="primary" onClick={() => navigate('/library/stats')}>
          {t('quickStats')}
        </Button>
        <Button variant="ghost" onClick={() => navigate('/home')}>
          {t('navHome')}
        </Button>
      </div>
    </div>
  );
});

export const InsufficientPlaysView = memo(function InsufficientPlaysView({
  year,
  plays,
  required,
}: {
  year: number;
  plays: number;
  required: number;
}) {
  const t = useT();
  const ratio = Math.max(0, Math.min(1, plays / Math.max(1, required)));
  const dashOffset = 283 * (1 - ratio);

  return (
    <div className="rc-state-card" data-ui="recap-insufficient">
      <div className="rc-ring-wrap">
        <svg className="rc-ring" viewBox="0 0 100 100" aria-hidden="true">
          <circle cx="50" cy="50" r="45" className="rc-ring__track" />
          <circle
            cx="50"
            cy="50"
            r="45"
            className="rc-ring__fill"
            strokeDasharray={283}
            strokeDashoffset={dashOffset}
          />
        </svg>
        <div className="rc-ring__label">
          <span className="rc-ring__num">{plays}</span>
          <span className="rc-ring__den">/ {required}</span>
        </div>
      </div>
      <h1 className="rc-state-card__title">{t('recapInsufficientTitle', { year })}</h1>
      <p className="rc-state-card__sub">{t('recapInsufficientSub', { required, year })}</p>
      <div className="rc-state-card__actions">
        <Button variant="primary" onClick={() => navigate('/home')}>
          {t('recapEmptyHint')}
        </Button>
      </div>
    </div>
  );
});

export const RecapLoadingView = memo(function RecapLoadingView({ year }: { year: number | null }) {
  const t = useT();
  const displayYear = year ?? new Date().getUTCFullYear();
  return (
    <div className="rc-loading" data-ui="recap-loading">
      <div className="rc-loading__orb">
        <SparklesIcon size={24} />
      </div>
      <div className="rc-loading__title">{t('recapLoadingTitle', { year: displayYear })}</div>
      <div className="rc-loading__sub">{t('recapLoadingSub')}</div>
      <div className="rc-loading__bars">
        <Skeleton width={260} height={14} radius={7} />
        <Skeleton width={190} height={14} radius={7} />
      </div>
    </div>
  );
});

export const RecapErrorView = memo(function RecapErrorView({ onRetry }: { onRetry: () => void }) {
  const t = useT();
  return (
    <div className="rc-center">
      <Empty
        icon={<WaveIcon size={26} />}
        title={t('recapError')}
        actionLabel={t('recapRetry')}
        actionIcon={<RefreshIcon size={14} />}
        onAction={onRetry}
      />
    </div>
  );
});

export const RecapSignedOutView = memo(function RecapSignedOutView() {
  const t = useT();
  return (
    <div className="rc-center">
      <Empty
        icon={<UserIcon size={26} />}
        title={t('recapSignInTitle')}
        hint={t('recapSignInSub')}
        actionLabel={t('signIn')}
        onAction={() =>
          void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {})
        }
      />
    </div>
  );
});
