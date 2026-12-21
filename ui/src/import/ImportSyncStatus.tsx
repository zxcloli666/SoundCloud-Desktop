import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ImportSyncEntry } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { StarCta } from '../sync-wait';
import { LoaderIcon, SyncIcon } from '../ui';
import { ImportSyncReconnect } from './ImportSyncReconnect';
import { agoOf, ERR_KEY } from './importFormat';

export const ImportSyncStatus = memo(function ImportSyncStatus({
  entry,
}: {
  entry: ImportSyncEntry;
}) {
  const t = useT();
  const lang = useLang();
  const premium = useSlice('import.sync', (s) => s?.premium ?? false);
  const running = useSlice('import.sync', (s) => s?.running === entry.id);
  const busy = useSlice('import.sync', (s) => s?.running != null);

  if (!entry.enabled) return null;

  if (!premium) {
    return (
      <div className="imp-sync-paused">
        <span className="imp-sync-paused__text">{t('impSyncPaused')}</span>
        <StarCta intent="extend" size="sm" />
      </div>
    );
  }

  if (entry.needs_reconnect || entry.error === 'ym_token_invalid') {
    return (
      <div className="imp-sync-errbox">
        <p className="imp-sync-err">{t('impSyncNeedsReconnect')}</p>
        <ImportSyncReconnect
          onSubmit={(token) =>
            void rpc('import.sync_reconnect', { id: entry.id, token }).catch(() => {})
          }
        />
      </div>
    );
  }

  const failed = entry.error;

  return (
    <div className="imp-sync-status">
      {running ? (
        <span className="imp-sync-status__run">
          <LoaderIcon size={11} className="sw-spin" />
          <span>{t('impStepSyncing')}</span>
        </span>
      ) : failed ? (
        <span className="imp-sync-err">{t(ERR_KEY[failed] ?? 'impErrUnknown')}</span>
      ) : (
        <span>{t('impSyncLast', { when: agoOf(entry.last_at, lang) })}</span>
      )}
      {entry.fresh > 0 && (
        <span className="imp-sync-fresh">{t('impSyncNew', { count: entry.fresh })}</span>
      )}
      <button
        type="button"
        disabled={busy}
        onClick={() => void rpc('import.sync_now', { id: entry.id }).catch(() => {})}
        className="imp-sync-now"
      >
        <SyncIcon size={11} />
        <span>{t(failed ? 'impActionRetry' : 'impSyncNow')}</span>
      </button>
    </div>
  );
});
