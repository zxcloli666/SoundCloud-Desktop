import { memo, useCallback } from 'react';
import { rpc } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { ChevronRightIcon, DownloadIcon, GlobeIcon } from '../ui';
import './OfflineEntryCard.css';

export const OfflineEntryCard = memo(function OfflineEntryCard() {
  const t = useT();

  const onEnter = useCallback(() => {
    void rpc('api.set_offline_bypass', { enabled: true })
      .then(() => navigate('/offline', true))
      .catch(() => {});
  }, []);

  return (
    <button type="button" onClick={onEnter} className="off-entry">
      <span className="off-entry__inner">
        <span className="off-entry__icon">
          <GlobeIcon size={18} />
          <span className="off-entry__badge">
            <DownloadIcon size={10} />
          </span>
        </span>
        <span className="off-entry__body">
          <span className="off-entry__title">{t('offContinueOffline')}</span>
          <span className="off-entry__desc">{t('offContinueOfflineDesc')}</span>
        </span>
        <span className="off-entry__chev">
          <ChevronRightIcon size={16} />
        </span>
      </span>
    </button>
  );
});
