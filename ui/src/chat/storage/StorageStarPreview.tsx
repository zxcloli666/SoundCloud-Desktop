import { memo, useState } from 'react';
import { useVisibleInterval } from '../../core';
import { useT } from '../../i18n';
import { StarCta } from '../../star-moments/StarParts';
import { ImageIcon, SparklesIcon } from '../../ui';
import { useCalmMotion } from '../media/mediaUtils';
import { QuotaRing } from './QuotaRing';

const DEMO_SHARES = [240, 520, 740, 380];

export const StorageStarPreview = memo(function StorageStarPreview() {
  const t = useT();
  const calm = useCalmMotion();
  const [step, setStep] = useState(0);

  useVisibleInterval(
    !calm,
    () => {
      setStep((s) => (s + 1) % DEMO_SHARES.length);
    },
    2400,
    false,
  );

  const share = DEMO_SHARES[step] ?? 420;
  const tone = share >= 700 ? 'warm' : 'mint';
  const heat = share >= 700 ? 45 : 0;

  return (
    <section data-ui="chat-storage-star" className="ch-sto-star">
      <div className="ch-sto-star__ring">
        <QuotaRing shareMilli={share} tone={tone} heat={heat} size={136} stroke={8}>
          <span className="ch-sto-star__unit">{t('chStoQuotaUnit')}</span>
        </QuotaRing>
      </div>
      <h2 className="ch-sto-star__title">{t('chStoStarTitle')}</h2>
      <ul className="ch-sto-star__list">
        <li>
          <ImageIcon size={15} />
          <span>{t('chStoStarAlbums')}</span>
        </li>
        <li>
          <SparklesIcon size={15} />
          <span>{t('chStoStarQuota')}</span>
        </li>
        <li>
          <ImageIcon size={15} />
          <span>{t('chStoStarRooms')}</span>
        </li>
      </ul>
      <StarCta />
    </section>
  );
});
