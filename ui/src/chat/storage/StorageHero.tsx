import { memo } from 'react';
import { useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useLang, useT } from '../../i18n';
import { StarCta } from '../../star-moments/StarParts';
import { formatBytes, LockIcon } from '../../ui';
import { QuotaRing } from './QuotaRing';
import { shallowEq } from './storageUtils';

function Fact({ label, value }: { label: string; value: string }) {
  return (
    <div className="ch-sto-hero__fact">
      <span className="ch-sto-hero__fact-label">{label}</span>
      <span className="ch-sto-hero__fact-val">{value}</span>
    </div>
  );
}

export const StorageHero = memo(function StorageHero() {
  const t = useT();
  const lang = useLang();
  const hero = useSlice(
    'ui.chat_storage_summary',
    (s) =>
      s
        ? {
            used: s.used,
            quota: s.quota,
            free: s.free,
            pct: s.pct,
            reserved: s.reserved,
            files: s.files,
            shareMilli: s.share_milli,
            ringTone: s.ring_tone,
            ringHeat: s.ring_heat,
            full: s.full,
            lapsed: s.lapsed,
          }
        : null,
    shallowEq,
  );
  if (!hero) return null;

  const usedStr = formatBytes(hero.used, lang);
  const quotaStr = formatBytes(hero.quota, lang);

  return (
    <ProfileScope id="chat-storage-hero">
      <section data-ui="chat-storage-hero" className="ch-sto-card ch-sto-card--hero">
        <div className="ch-sto-hero">
          <QuotaRing
            shareMilli={hero.shareMilli}
            tone={hero.ringTone}
            heat={hero.ringHeat}
            size={124}
            stroke={9}
            ariaValueText={t('chStoRingValue', { used: usedStr, quota: quotaStr })}
          >
            <span className="ch-sto-hero__used">{usedStr}</span>
            <span className="ch-sto-hero__of">{t('chStoRingOf', { quota: quotaStr })}</span>
          </QuotaRing>

          <div className="ch-sto-hero__info">
            <div className="ch-sto-hero__head">
              <span className="ch-sto-hero__pct">{hero.pct}%</span>
              <span className={hero.full ? 'ch-sto-hero__status is-full' : 'ch-sto-hero__status'}>
                {hero.full
                  ? t('chStoFull')
                  : t('chStoFreeLeft', { size: formatBytes(hero.free, lang) })}
              </span>
            </div>
            <div className="ch-sto-hero__facts">
              <Fact label={t('chStoFactFiles')} value={String(hero.files)} />
              <Fact
                label={t('chStoFactUploading')}
                value={hero.reserved > 0 ? formatBytes(hero.reserved, lang) : '—'}
              />
            </div>
          </div>
        </div>

        {hero.lapsed && (
          <div data-ui="chat-storage-lapsed" className="ch-sto-hero__lapsed">
            <LockIcon size={14} />
            <span className="ch-sto-hero__lapsed-text">{t('chStoLapsed')}</span>
            <StarCta size="sm" />
          </div>
        )}
      </section>
    </ProfileScope>
  );
});
