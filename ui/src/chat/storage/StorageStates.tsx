import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { AlertCircleIcon, Button, ImageIcon, RotateCcwIcon } from '../../ui';
import { tPlural } from '../threadFormat';
import { shallowEq, storageErrorKey } from './storageUtils';

export const StorageLoadingSkeleton = memo(function StorageLoadingSkeleton() {
  return (
    <div className="ch-sto-skel">
      <div className="ch-sto-skel__hero" />
      <div className="ch-sto-skel__grid">
        {Array.from({ length: 12 }, (_, i) => (
          <span key={i} className="ch-sto-skel__tile" />
        ))}
      </div>
    </div>
  );
});

export const StorageGridSkeleton = memo(function StorageGridSkeleton() {
  return (
    <div className="ch-sto-skel__grid">
      {Array.from({ length: 12 }, (_, i) => (
        <span key={i} className="ch-sto-skel__tile" />
      ))}
    </div>
  );
});

export const StoragePageError = memo(function StoragePageError() {
  const t = useT();
  const lang = useLang();
  const state = useSlice(
    'ui.chat_storage_summary',
    (s) => ({
      error: s?.usage_error ?? null,
      rateLimited: s?.usage_rate_limited ?? false,
      cooldownLeftS: s?.usage_cooldown_left_s ?? 0,
    }),
    shallowEq,
  );
  const { error, rateLimited, cooldownLeftS } = state;
  const btnLabel =
    cooldownLeftS > 0
      ? tPlural(t, lang, cooldownLeftS, 'chStoRetryInOne', 'chStoRetryInFew', 'chStoRetryInOther')
      : t('chStoRetry');

  return (
    <div data-ui="chat-storage-error" className="ch-sto-state">
      <AlertCircleIcon size={28} />
      <h2>{rateLimited ? t('chStoErrLimitedTitle') : t('chStoErrTitle')}</h2>
      {error && <p>{t(storageErrorKey(error))}</p>}
      <Button
        variant="default"
        size="sm"
        disabled={cooldownLeftS > 0}
        icon={<RotateCcwIcon size={13} />}
        onClick={() => void rpc('ui.chat_storage_reload').catch(() => {})}
      >
        {btnLabel}
      </Button>
    </div>
  );
});

export const StorageItemsError = memo(function StorageItemsError({
  cooldownLeftS,
}: {
  cooldownLeftS: number;
}) {
  const t = useT();
  const lang = useLang();
  const btnLabel =
    cooldownLeftS > 0
      ? tPlural(t, lang, cooldownLeftS, 'chStoRetryInOne', 'chStoRetryInFew', 'chStoRetryInOther')
      : t('chStoRetry');

  return (
    <div className="ch-sto-state">
      <AlertCircleIcon size={24} />
      <p>{t('chStoErrGeneric')}</p>
      <Button
        variant="default"
        size="sm"
        disabled={cooldownLeftS > 0}
        icon={<RotateCcwIcon size={13} />}
        onClick={() => void rpc('ui.chat_storage_reload').catch(() => {})}
      >
        {btnLabel}
      </Button>
    </div>
  );
});

export const StorageEmpty = memo(function StorageEmpty({ filtered }: { filtered: boolean }) {
  const t = useT();
  return (
    <div data-ui="chat-storage-empty" className="ch-sto-state">
      <ImageIcon size={28} />
      <h2>{filtered ? t('chStoEmptyChatTitle') : t('chStoEmptyTitle')}</h2>
      {!filtered && <p>{t('chStoEmptyLine')}</p>}
    </div>
  );
});
