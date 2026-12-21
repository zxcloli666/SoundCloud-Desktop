import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ResetPlan } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  ClockIcon,
  CloudIcon,
  EyeOffIcon,
  KeyRoundIcon,
  LoaderIcon,
  Modal,
  MonitorSmartphoneIcon,
  RotateCcwIcon,
  TrashIcon,
} from '../ui';

function desktopOs(): 'mac' | 'win' | 'linux' {
  if (typeof navigator === 'undefined') return 'linux';
  const p = navigator.platform.toLowerCase();
  if (p.includes('mac')) return 'mac';
  if (p.includes('win')) return 'win';
  return 'linux';
}

function whereKey(plan: ResetPlan, os: 'mac' | 'win' | 'linux'): MessageKey {
  if (plan === 'probe') return 'kcResetProbe';
  if (plan === 'in_place') {
    if (os === 'mac') return 'kcResetOsMac';
    if (os === 'win') return 'kcResetOsWin';
    return 'kcResetOsLinux';
  }
  if (os === 'mac') return 'kcResetFileMac';
  if (os === 'win') return 'kcResetFileWin';
  return 'kcResetFileLinux';
}

export const ResetKeysDialog = memo(function ResetKeysDialog({
  open,
  onClose,
  onDone,
}: {
  open: boolean;
  onClose: () => void;
  onDone?: () => void;
}) {
  const t = useT();
  const plan = useSlice('chat.status', (s) => s?.reset_plan ?? 'file');
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);

  const close = () => {
    if (busy) return;
    setFailed(false);
    onClose();
  };

  const confirm = () => {
    if (busy) return;
    setBusy(true);
    setFailed(false);
    void rpc('chat.reset_keys', { plan })
      .then(() => {
        setBusy(false);
        onClose();
        onDone?.();
      })
      .catch(() => {
        setBusy(false);
        setFailed(true);
      });
  };

  return (
    <Modal open={open} closeLabel={t('close')} onClose={close} width={420} bare locked={busy}>
      <div
        data-ui="chat-keys-reset"
        data-state={busy ? 'working' : failed ? 'failed' : 'ready'}
        className="kc-inner"
      >
        <div className="kc-icon kc-icon--bad">
          <RotateCcwIcon size={20} />
        </div>
        <h2 className="kc-title" style={{ fontSize: 17 }}>
          {t('kcResetTitle')}
        </h2>
        <div className="kc-lost">
          <span className="kc-lost__icon">
            <TrashIcon size={15} />
          </span>
          <span>{t('kcResetLost')}</span>
        </div>
        <ul className="kc-list">
          <li className="kc-list__row">
            <span className="kc-list__ic kc-list__ic--ok">
              <CloudIcon size={15} />
            </span>
            <span>{t('kcResetBack')}</span>
          </li>
          <li className="kc-list__row">
            <span className="kc-list__ic">
              <ClockIcon size={15} />
            </span>
            <span>{t('kcResetHistory')}</span>
          </li>
          <li className="kc-list__row">
            <span className="kc-list__ic">
              <EyeOffIcon size={15} />
            </span>
            <span>{t('kcResetHidden')}</span>
          </li>
          <li className="kc-list__row">
            <span className="kc-list__ic">
              <MonitorSmartphoneIcon size={15} />
            </span>
            <span>{t('kcResetOthers')}</span>
          </li>
          <li className="kc-list__row">
            <span className="kc-list__ic kc-list__ic--warn">
              <KeyRoundIcon size={15} />
            </span>
            <span data-ui="chat-keys-reset-where">{t(whereKey(plan, desktopOs()))}</span>
          </li>
        </ul>
        {failed && (
          <p role="alert" className="kc-err">
            {t('kcResetFailed')}
          </p>
        )}
        <div className="kc-actions">
          <button
            type="button"
            data-ui="chat-keys-reset-confirm"
            disabled={busy}
            aria-busy={busy}
            onClick={confirm}
            className="kc-btn kc-btn--danger"
          >
            {busy && <LoaderIcon size={14} className="kc-spin" />}
            {t(busy ? 'kcResetWorking' : 'kcResetConfirm')}
          </button>
          <button type="button" disabled={busy} onClick={close} className="kc-btn">
            {t('kcResetCancel')}
          </button>
        </div>
      </div>
    </Modal>
  );
});
