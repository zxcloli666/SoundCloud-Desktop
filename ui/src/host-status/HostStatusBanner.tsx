import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { CloseIcon, StarIcon } from '../ui';
import './HostStatus.css';

export const HostStatusBanner = memo(function HostStatusBanner() {
  const t = useT();
  const mode = useSlice('api.hosts', (h) => {
    if (!h) return 'none' as const;
    if (h.failover === 'star_active' && !h.banner_dismissed) return 'star' as const;
    if ((h.failover === 'star_offer' || h.failover === 'all_down') && h.modal_dismissed) {
      if (h.failover === 'all_down' && h.remote === 'up') return 'network' as const;
      return 'outage' as const;
    }
    return 'none' as const;
  });

  if (mode === 'none') return null;

  return (
    <div className="hs-pill" role="status">
      {mode === 'star' ? (
        <>
          <span className="hs-pill__star">
            <StarIcon size={12} filled />
          </span>
          <span className="hs-pill__text" title={t('hsBannerViaStar')}>
            {t('hsBannerViaStar')}
          </span>
          <button
            type="button"
            aria-label={t('close')}
            onClick={() => void rpc('api.dismiss_banner').catch(() => {})}
            className="hs-pill__close"
          >
            <CloseIcon size={12} />
          </button>
        </>
      ) : (
        <>
          <span className="hs-pill__text">
            {t(mode === 'network' ? 'hsBannerNetwork' : 'hsBannerOutage')}
          </span>
          <button
            type="button"
            onClick={() => void rpc('api.reopen_modal').catch(() => {})}
            className="hs-pill__details"
          >
            {t('hsBannerDetails')}
          </button>
        </>
      )}
    </div>
  );
});
