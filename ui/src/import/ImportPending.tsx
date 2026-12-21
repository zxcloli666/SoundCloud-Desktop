import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ImportPendingCreate } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Button, LockIcon, RotateCcwIcon } from '../ui';

const EMPTY_CREATES: ImportPendingCreate[] = [];

export const ImportPending = memo(function ImportPending() {
  const t = useT();
  const pendingState = useSlice('import.state', (s) => s?.result?.pending_state ?? null);
  const pendingCreates = useSlice(
    'import.state',
    (s) => s?.result?.pending_creates ?? EMPTY_CREATES,
  );
  const cooling = useSlice('library.sync', (s) => s?.cooling ?? false);

  if (pendingState === 'relogin') {
    return (
      <div className="imp-pending">
        <p className="imp-pending__warn">{t('impRelogin')}</p>
        <Button
          variant="ghost"
          size="xs"
          icon={<LockIcon size={12} />}
          onClick={() =>
            void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {})
          }
        >
          {t('syncSignIn')}
        </Button>
      </div>
    );
  }

  if (pendingState === 'failed') {
    const failed = pendingCreates.filter((create) => create.state === 'failed');
    return (
      <div className="imp-pending">
        {failed.map((create) => (
          <p key={create.title} className="imp-pending__bad">
            {t('impCreateFailed', { title: create.title })}
          </p>
        ))}
        <Button
          variant="ghost"
          size="xs"
          disabled={cooling}
          icon={<RotateCcwIcon size={12} />}
          onClick={() => void rpc('import.retry_pending').catch(() => {})}
        >
          {t('retry')}
        </Button>
      </div>
    );
  }

  if (pendingState === 'delayed') {
    return <p className="imp-pending__warn">{t('impDelayed')}</p>;
  }

  if (pendingState === 'queued') {
    return <p className="imp-pending__muted">{t('impPending')}</p>;
  }

  return null;
});
