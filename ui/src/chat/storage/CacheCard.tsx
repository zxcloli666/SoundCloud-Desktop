import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { Button, formatBytes, HardDriveIcon, TrashIcon } from '../../ui';
import { shallowEq } from './storageUtils';

export const CacheCard = memo(function CacheCard() {
  const t = useT();
  const lang = useLang();
  const cache = useSlice(
    'ui.chat_storage_summary',
    (s) =>
      s
        ? {
            cacheBytes: s.cacheBytes,
            cacheLoading: s.cacheLoading,
            cacheFailed: s.cacheFailed,
            cacheClearing: s.cacheClearing,
            cacheFreed: s.cacheFreed,
          }
        : null,
    shallowEq,
  );
  if (!cache) return null;

  const val = cache.cacheLoading
    ? '…'
    : cache.cacheFailed
      ? t('chStoCacheFailed')
      : formatBytes(cache.cacheBytes, lang);

  return (
    <section data-ui="chat-storage-cache" className="ch-sto-card">
      <div className="ch-sto-cache">
        <span className="ch-sto-cache__ico">
          <HardDriveIcon size={18} />
        </span>
        <div className="ch-sto-cache__copy">
          <h2 className="ch-sto-card__title">{t('chStoCacheTitle')}</h2>
          <p className="ch-sto-card__desc">{t('chStoCacheDesc')}</p>
        </div>
        <div className="ch-sto-cache__right">
          <span className="ch-sto-cache__val">{val}</span>
          {cache.cacheFreed !== null && (
            <span className="ch-sto-cache__freed">
              {t('chStoCacheFreed', { size: formatBytes(cache.cacheFreed, lang) })}
            </span>
          )}
          <Button
            variant="default"
            size="xs"
            disabled={cache.cacheClearing || cache.cacheLoading || cache.cacheBytes === 0}
            icon={<TrashIcon size={12} />}
            onClick={() => void rpc('ui.chat_storage_cache_clear').catch(() => {})}
          >
            {t('chStoCacheClear')}
          </Button>
        </div>
      </div>
    </section>
  );
});
