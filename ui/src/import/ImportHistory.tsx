import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { ImportHistoryEntry } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, RotateCcwIcon } from '../ui';
import { ImportSourceIcon } from './ImportSourceIcon';
import { ImportSyncSwitch } from './ImportSyncSwitch';
import './ImportHistory.css';

const EMPTY_HISTORY: ImportHistoryEntry[] = [];

export const ImportHistory = memo(function ImportHistory() {
  const t = useT();
  const history = useSlice('import.history', (list) => list ?? EMPTY_HISTORY);

  useEffect(() => {
    return () => {
      void rpc('import.sync_acknowledge').catch(() => {});
    };
  }, []);

  if (history.length === 0) return null;

  return (
    <div className="imp-hist">
      <p className="imp-hist__head">{t('impHistory')}</p>
      <ul className="imp-hist__list">
        {history.map((entry) => (
          <li key={entry.id} className="imp-hist__item">
            <div className="imp-hist__row">
              <span className="imp-hist__ico">
                <ImportSourceIcon kind={entry.kind} size={14} />
              </span>
              <span className="imp-hist__title">{entry.title}</span>
              <span className="imp-mono imp-hist__ratio">
                {entry.found}/{entry.total}
              </span>
              {entry.request && (
                <button
                  type="button"
                  aria-label={t('impRerun')}
                  title={t('impRerun')}
                  onClick={() => void rpc('import.rerun_history', { id: entry.id }).catch(() => {})}
                  className="imp-hist__btn"
                >
                  <RotateCcwIcon size={13} />
                </button>
              )}
              <button
                type="button"
                aria-label={t('impForget')}
                title={t('impForget')}
                onClick={() => void rpc('import.forget_history', { id: entry.id }).catch(() => {})}
                className="imp-hist__btn imp-hist__del"
              >
                <CloseIcon size={11} />
              </button>
            </div>
            {entry.sync && (
              <div className="imp-hist__sync">
                <ImportSyncSwitch history={entry} />
              </div>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
});
