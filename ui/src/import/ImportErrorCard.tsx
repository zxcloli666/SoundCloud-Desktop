import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ImportFailure } from '../core/gen/rpc';
import { useT } from '../i18n';
import { AlertCircleIcon, Button, LockIcon, RotateCcwIcon } from '../ui';
import { ACTION_KEY, ERR_KEY, failureHintKey } from './importFormat';

export const ImportErrorCard = memo(function ImportErrorCard({
  failure,
}: {
  failure: ImportFailure;
}) {
  const t = useT();
  const kind = useSlice('import.state', (s) => s?.kind ?? null);
  const action = failure.action;

  const run = () => {
    if (action === 'retry') {
      void rpc('import.retry').catch(() => {});
    } else if (action === 'signin') {
      void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {});
    } else if (action === 'reconnect') {
      void rpc('import.discard')
        .then(() => rpc('import.open_dialog', { tab: 'yandex', value: '' }))
        .catch(() => {});
    } else {
      void rpc('import.discard').catch(() => {});
    }
  };

  return (
    <div role="alert" className="imp-err-card">
      <span className="imp-err-card__ico">
        <AlertCircleIcon size={16} />
      </span>
      <div className="imp-err-card__body">
        <p className="imp-err-card__title">
          {t(ERR_KEY[failure.code] ?? 'impErrUnknown', { status: failure.status ?? '' })}
        </p>
        <p className="imp-err-card__hint">{t(failureHintKey(failure.code, kind))}</p>
        <div className="imp-err-card__act">
          <Button
            variant="ghost"
            size="xs"
            icon={action === 'signin' ? <LockIcon size={12} /> : <RotateCcwIcon size={12} />}
            onClick={run}
          >
            {t(ACTION_KEY[action])}
          </Button>
        </div>
      </div>
    </div>
  );
});
