import { memo } from 'react';
import { useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useLang, useT } from '../../i18n';
import { StarCta } from '../../star-moments/StarParts';
import { formatBytes } from '../../ui';
import { QuotaRing } from './QuotaRing';
import { shallowEq } from './storageUtils';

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
            reserved: s.reserved,
            files: s.files,
            shareMilli: s.shareMilli,
            ringTone: s.ringTone,
            ringHeat: s.ringHeat,
            full: s.full,
            lapsed: s.lapsed,
          }
        : null,
    shallowEq,
  );
  if (!hero) return null;

  const usedStr = formatBytes(hero.used, lang);
  const quotaStr = formatBytes(hero.quota, lang);
  const freeStr = formatBytes(hero.free, lang);

  return (
    <ProfileScope id="chat-storage-hero">
      <section data-ui="chat-storage-hero" className="ch-sto-hero">
        <QuotaRing
          shareMilli={hero.shareMilli}
          tone={hero.ringTone}
          heat={hero.ringHeat}
          size={134}
          stroke={8}
          ariaValueText={t('chStoRingValue', { used: usedStr, quota: quotaStr })}
        >
          <span className="ch-sto-hero__used">{usedStr}</span>
          <span className="ch-sto-hero__of">{t('chStoRingOf', { quota: quotaStr })}</span>
        </QuotaRing>

        <div className="ch-sto-hero__info">
          <div className={hero.full ? 'ch-sto-hero__status is-full' : 'ch-sto-hero__status'}>
            {hero.full ? t('chStoFull') : t('chStoFreeLeft', { size: freeStr })}
          </div>
          <div className="ch-sto-hero__facts">
            <div className="ch-sto-hero__fact">
              <span className="ch-sto-hero__fact-label">{t('chStoFactFiles')}</span>
              <strong className="ch-sto-hero__fact-val">{hero.files}</strong>
            </div>
            {hero.reserved > 0 && (
              <div className="ch-sto-hero__fact">
                <span className="ch-sto-hero__fact-label">{t('chStoFactUploading')}</span>
                <strong className="ch-sto-hero__fact-val">
                  {formatBytes(hero.reserved, lang)}
                </strong>
              </div>
            )}
          </div>

          {hero.lapsed && (
            <div className="ch-sto-hero__lapsed">
              <span>{t('chStoLapsed')}</span>
              <StarCta size="sm" />
            </div>
          )}
        </div>
      </section>
    </ProfileScope>
  );
});
