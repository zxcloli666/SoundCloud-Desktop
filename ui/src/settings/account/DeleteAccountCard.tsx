import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { Modal, TrashIcon } from '../../ui';
import { SettingsButton, SettingsRow } from '../primitives';

export const DeleteAccountModal = memo(function DeleteAccountModal({
  open,
  busy,
  error,
  onClose,
  onConfirm,
}: {
  open: boolean;
  busy: boolean;
  error: string | null;
  onClose: () => void;
  onConfirm: () => void;
}) {
  const t = useT();

  return (
    <Modal
      open={open}
      icon={<TrashIcon size={17} />}
      title={t('accDeleteModalTitle')}
      closeLabel={t('close')}
      onClose={onClose}
      width={420}
    >
      <div className="acc-del-wrap" data-ui="delete-account-dialog">
        <p className="acc-del-desc">{t('accDeleteModalDesc')}</p>
        {error && (
          <p className="acc-del-err" data-ui="delete-account-error">
            {error}
          </p>
        )}
        <div className="acc-del-actions">
          <SettingsButton label={t('cancel')} disabled={busy} onClick={onClose} />
          <SettingsButton
            tone="danger"
            disabled={busy}
            label={busy ? t('accDeleteBusy') : t('accDeleteConfirm')}
            onClick={onConfirm}
          />
        </div>
      </div>
    </Modal>
  );
});

export const DeleteAccountCard = memo(function DeleteAccountCard() {
  const t = useT();
  const account = useSlice('auth.account', (a) => a);
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const close = useCallback(() => {
    if (busy) return;
    setError(null);
    setOpen(false);
  }, [busy]);

  const confirm = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      await rpc('auth.delete_account');
      setOpen(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : t('accDeleteErr'));
    } finally {
      setBusy(false);
    }
  }, [t]);

  if (!account?.loaded || !account.is_native || account.sc_connected) return null;

  return (
    <>
      <SettingsRow
        title={
          <span className="set-inline-row" data-ui="delete-account-row">
            <TrashIcon size={15} />
            <span>{t('accDeleteTitle')}</span>
          </span>
        }
        desc={t('accDeleteRowDesc')}
      >
        <SettingsButton
          tone="danger"
          label={t('accDeleteBtn')}
          onClick={() => {
            setError(null);
            setOpen(true);
          }}
        />
      </SettingsRow>
      <DeleteAccountModal
        open={open}
        busy={busy}
        error={error}
        onClose={close}
        onConfirm={() => void confirm()}
      />
    </>
  );
});
