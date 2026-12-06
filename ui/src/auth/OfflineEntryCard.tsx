import { memo } from 'react';
import { useT } from '../i18n';
import { ChevronRightIcon, DownloadIcon, GlobeIcon } from '../ui';

export const OfflineEntryCard = memo(function OfflineEntryCard({
  onClick,
}: {
  onClick: () => void;
}) {
  const t = useT();
  return (
    <button type="button" onClick={onClick} className="au-offline">
      <span className="au-offline__sheen" aria-hidden="true" />
      <span className="au-offline__hover" aria-hidden="true" />
      <span className="au-offline__inner">
        <span className="au-offline__icon">
          <GlobeIcon size={18} />
          <span className="au-offline__badge">
            <DownloadIcon size={10} />
          </span>
        </span>
        <span className="au-offline__copy">
          <span className="au-offline__title">{t('auContinueOffline')}</span>
          <span className="au-offline__desc">{t('auContinueOfflineDesc')}</span>
        </span>
        <span className="au-offline__chev">
          <ChevronRightIcon size={16} />
        </span>
      </span>
    </button>
  );
});
