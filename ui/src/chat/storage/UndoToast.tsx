import { memo } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { CloseIcon, formatBytes, LoaderIcon, RotateCcwIcon } from '../../ui';
import { tPlural } from '../threadFormat';
import { storageErrorKey } from './storageUtils';

export const UndoToast = memo(function UndoToast() {
  const t = useT();
  const lang = useLang();
  const undo = useSlice('ui.chat_storage_summary', (s) => s?.undo ?? null);
  const outcome = useSlice('ui.chat_storage_summary', (s) => s?.outcome ?? null);

  if (!undo && !outcome) return null;

  if (undo) {
    const pct = Math.min(100, Math.max(0, (undo.left_ms / Math.max(1, undo.total_ms)) * 100));
    const title = tPlural(
      t,
      lang,
      undo.count,
      'chStoUndoDeletedOne',
      'chStoUndoDeletedFew',
      'chStoUndoDeletedOther',
    );
    const sub =
      undo.error === 'quota_exceeded' && undo.quota_used !== null && undo.quota_limit !== null
        ? t('chStoUndoQuota', {
            used: formatBytes(undo.quota_used, lang),
            quota: formatBytes(undo.quota_limit, lang),
          })
        : undo.error
          ? t(storageErrorKey(undo.error))
          : t('chStoUndoFreed', { size: formatBytes(undo.freed, lang) });

    return createPortal(
      <div role="status" data-ui="chat-storage-undo" className="ch-sto-undo">
        <div className="ch-sto-undo__body">
          <strong className="ch-sto-undo__title">{title}</strong>
          <span className={undo.error ? 'ch-sto-undo__sub is-err' : 'ch-sto-undo__sub'}>{sub}</span>
        </div>
        <button
          type="button"
          disabled={undo.restoring}
          onClick={() => void rpc('ui.chat_storage_undo_restore').catch(() => {})}
          className="ch-sto-undo__btn"
        >
          {undo.restoring ? (
            <LoaderIcon size={12} className="ch-spin" />
          ) : (
            <RotateCcwIcon size={12} />
          )}
          <span>{t('chStoUndoAction')}</span>
          {!undo.restoring && undo.left_s > 0 && (
            <span className="ch-sto-undo__sec">{undo.left_s}s</span>
          )}
        </button>
        <span className="ch-sto-undo__bar" aria-hidden="true">
          <span className="ch-sto-undo__fill" style={{ width: `${pct}%` }} />
        </span>
      </div>,
      document.body,
    );
  }

  if (!outcome) return null;
  let message = '';
  let isErr = false;
  if (outcome.kind === 'restored') {
    message =
      outcome.missed > 0
        ? tPlural(
            t,
            lang,
            outcome.missed,
            'chStoUndoMissedOne',
            'chStoUndoMissedFew',
            'chStoUndoMissedOther',
            { restored: outcome.restored },
          )
        : tPlural(
            t,
            lang,
            outcome.restored,
            'chStoUndoRestoredOne',
            'chStoUndoRestoredFew',
            'chStoUndoRestoredOther',
          );
  } else if (outcome.kind === 'quota') {
    isErr = true;
    message = t('chStoUndoQuota', {
      used: formatBytes(outcome.used, lang),
      quota: formatBytes(outcome.quota, lang),
    });
  } else {
    isErr = true;
    message = t(storageErrorKey(outcome.code));
  }

  return createPortal(
    <div role="status" data-ui="chat-storage-undo" className="ch-sto-undo">
      <span className={isErr ? 'ch-sto-undo__sub is-err' : 'ch-sto-undo__title'}>{message}</span>
      <button
        type="button"
        aria-label={t('chStoClose')}
        onClick={() => void rpc('ui.chat_storage_undo_dismiss').catch(() => {})}
        className="ch-icon-round"
      >
        <CloseIcon size={12} />
      </button>
    </div>,
    document.body,
  );
});
