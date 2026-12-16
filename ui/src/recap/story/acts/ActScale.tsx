import { memo } from 'react';
import type { RecapData } from '../../../core/gen/rpc';
import { useT } from '../../../i18n';
import { formatCount, SparklesIcon } from '../../../ui';
import { formatTopPct } from '../../types';

export const ActScale = memo(function ActScale({ data }: { data: RecapData }) {
  const t = useT();
  const { totals } = data;
  const delta = totals.prevYear?.minutesDeltaPct;
  const topPct = totals.topListenerPct;
  const beatPct = topPct != null ? Math.max(1, Math.min(99, Math.round(100 - topPct))) : null;

  return (
    <div className="rc-act rc-act--scale">
      <div className="rc-eyebrow">{t('recapActScaleEyebrow')}</div>
      <div className="rc-hero-num">{formatCount(totals.minutes)}</div>
      <div className="rc-hero-unit">{t('recapMinutes')}</div>
      {topPct != null && (
        <div className="rc-rank-banner">
          <SparklesIcon size={15} />
          <span>
            {topPct <= 5
              ? t('recapTopListenerBadge', { pct: formatTopPct(topPct) })
              : t('recapMoreThanListeners', { pct: beatPct ?? 80 })}
          </span>
        </div>
      )}
      <div className="rc-scale-strip">
        <div className="rc-scale-stat">
          <span className="rc-scale-stat__val">{formatCount(totals.hours)}</span>
          <span className="rc-scale-stat__lbl">
            {t('recapScaleHours', { hours: formatCount(totals.hours) }).replace(
              /^[0-9.,\s]+/,
              '',
            ) || t('recapScaleHours', { hours: formatCount(totals.hours) })}
          </span>
        </div>
        <div className="rc-scale-stat">
          <span className="rc-scale-stat__val">{formatCount(totals.activeDays)}</span>
          <span className="rc-scale-stat__lbl">{t('recapScaleActiveDays')}</span>
        </div>
        <div className="rc-scale-stat">
          <span className="rc-scale-stat__val">{formatCount(totals.uniqueTracks)}</span>
          <span className="rc-scale-stat__lbl">{t('recapScaleTracks')}</span>
        </div>
      </div>
      {typeof delta === 'number' && delta !== 0 && totals.prevYear && (
        <div className="rc-pill-row">
          <span className={delta > 0 ? 'rc-pill is-pos' : 'rc-pill is-neg'}>
            {delta > 0
              ? t('recapScalePrevUp', { pct: delta, year: totals.prevYear.year })
              : t('recapScalePrevDown', { pct: delta, year: totals.prevYear.year })}
          </span>
        </div>
      )}
    </div>
  );
});
