import { memo, useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { Button, CloseIcon, formatBytes, TrashIcon, TriangleAlertIcon } from '../../ui';
import { tPlural } from '../threadFormat';
import { storageErrorKey } from './storageUtils';

export const DeleteAllCard = memo(function DeleteAllCard() {
  const t = useT();
  const disabled = useSlice('ui.chat_storage_summary', (s) => !(s?.anything ?? false));
  return (
    <section data-ui="chat-storage-danger" className="ch-sto-card is-danger">
      <div className="ch-sto-danger-row">
        <div className="ch-sto-danger-row__copy">
          <h2 className="ch-sto-danger-row__title">{t('chStoDelAllTitle')}</h2>
          <p className="ch-sto-danger-row__hint">{t('chStoDelAllHint')}</p>
        </div>
        <Button
          variant="danger"
          size="sm"
          data-ui="chat-storage-delete-all-open"
          disabled={disabled}
          icon={<TrashIcon size={13} />}
          onClick={() => void rpc('ui.chat_storage_delete_all_open').catch(() => {})}
        >
          {t('chStoDelAllAction')}
        </Button>
      </div>
    </section>
  );
});

export const DeleteAllDialog = memo(function DeleteAllDialog() {
  const t = useT();
  const lang = useLang();
  const dialog = useSlice('ui.chat_media_overlays', (o) => o?.delete_all_confirm ?? null);
  const [typed, setTyped] = useState('');

  useEffect(() => {
    if (!dialog) setTyped('');
  }, [dialog]);

  if (!dialog) return null;

  const word = t('chStoDelAllWord');
  const matches = typed.trim().toLocaleUpperCase() === word.toLocaleUpperCase();
  const close = () => {
    if (!dialog.busy) void rpc('ui.chat_storage_delete_all_close').catch(() => {});
  };

  const confirmLabel =
    dialog.cooldown_left_s > 0
      ? tPlural(
          t,
          lang,
          dialog.cooldown_left_s,
          'chStoRetryInOne',
          'chStoRetryInFew',
          'chStoRetryInOther',
        )
      : t('chStoDelAllConfirm');

  return createPortal(
    <div
      role="dialog"
      aria-modal="true"
      aria-label={t('chStoDelAllTitle')}
      data-ui="chat-storage-delete-all-dialog"
      className="ch-sto-modal-bg"
      onClick={(e) => {
        if (e.target === e.currentTarget) close();
      }}
    >
      <div className="ch-sto-modal">
        <div className="ch-sto-modal__head">
          <div className="ch-sto-modal__title-ico">
            <TriangleAlertIcon size={16} />
            <h3>{t('chStoDelAllTitle')}</h3>
          </div>
          <button
            type="button"
            aria-label={t('chStoClose')}
            disabled={dialog.busy}
            onClick={close}
            className="ch-icon-round"
          >
            <CloseIcon size={14} />
          </button>
        </div>

        <p className="ch-sto-modal__warn">
          {t('chStoDelAllWarn', { seconds: dialog.restore_window_s })}
        </p>

        <div className="ch-sto-modal__stats">
          <div className="ch-sto-modal__stat">
            <strong>{dialog.files}</strong>
            <span>{t('chStoFactFiles')}</span>
          </div>
          <div className="ch-sto-modal__stat">
            <strong>{formatBytes(dialog.bytes, lang)}</strong>
            <span>{t('chStoDelSize')}</span>
          </div>
        </div>

        <label className="ch-sto-modal__field">
          <span>{t('chStoDelAllType', { word })}</span>
          <input
            type="text"
            value={typed}
            onChange={(e) => setTyped(e.target.value)}
            placeholder={word}
            autoFocus
            disabled={dialog.busy}
            className="ch-sto-modal__input"
          />
        </label>

        {dialog.error && (
          <p role="alert" className="ch-sto-modal__err">
            {t(storageErrorKey(dialog.error))}
          </p>
        )}

        <div className="ch-sto-modal__acts">
          <Button variant="default" size="sm" disabled={dialog.busy} onClick={close}>
            {t('chStoCancel')}
          </Button>
          <Button
            variant="danger"
            size="sm"
            disabled={!matches || dialog.busy || dialog.cooldown_left_s > 0}
            icon={<TrashIcon size={13} />}
            onClick={() => void rpc('ui.chat_storage_delete_all_confirm').catch(() => {})}
          >
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>,
    document.body,
  );
});
