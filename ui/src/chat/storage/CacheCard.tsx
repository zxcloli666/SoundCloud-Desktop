import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { Button, CircleCheckIcon, formatBytes, HardDriveIcon, LoaderIcon } from '../../ui';
import { StoragePanelTitle } from './StoragePanelTitle';
import { shallowEq } from './storageUtils';

export const CacheCard = memo(function CacheCard() {
  const t = useT();
  const lang = useLang();
  const cache = useSlice(
    'ui.chat_storage_summary',
    (s) =>
      s
        ? {
            cacheBytes: s.cache_bytes,
            cacheLoading: s.cache_loading,
            cacheFailed: s.cache_failed,
            cacheClearing: s.cache_clearing,
            cacheFreed: s.cache_freed,
          }
        : null,
    shallowEq,
  );
  if (!cache) return null;

  return (
    <section data-ui="chat-storage-cache" className="ch-sto-card">
      <StoragePanelTitle icon={<HardDriveIcon size={13} />} title={t('chStoCacheTitle')} />
      <div className="ch-sto-cache">
        <div className="ch-sto-cache__copy">
          {cache.cacheFailed ? (
            <span className="ch-sto-cache__failed">{t('chStoCacheFailed')}</span>
          ) : cache.cacheLoading ? (
            <span className="ch-sto-cache__skel" />
          ) : (
            <span className="ch-sto-cache__val">{formatBytes(cache.cacheBytes, lang)}</span>
          )}
          <span className="ch-sto-cache__desc">{t('chStoCacheDesc')}</span>
        </div>
        <Button
          variant="default"
          size="sm"
          disabled={cache.cacheClearing || cache.cacheLoading || cache.cacheBytes === 0}
          icon={cache.cacheClearing ? <LoaderIcon size={12} className="ch-spin" /> : undefined}
          onClick={() => void rpc('ui.chat_storage_cache_clear').catch(() => {})}
        >
          {t('chStoCacheClear')}
        </Button>
      </div>
      {cache.cacheFreed !== null && (
        <div className="ch-sto-cache__freed">
          <CircleCheckIcon size={13} />
          <span>{t('chStoCacheFreed', { size: formatBytes(cache.cacheFreed, lang) })}</span>
        </div>
      )}
    </section>
  );
});
