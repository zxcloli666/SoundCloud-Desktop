import { memo } from 'react';
import { rpc, usePageVisible, useSlice } from '../core';
import { useT } from '../i18n';
import {
  Button,
  ClockIcon,
  CloudIcon,
  EyeOffIcon,
  KeyRoundIcon,
  LoaderIcon,
  LogInIcon,
  Modal,
  MonitorSmartphoneIcon,
  RefreshIcon,
  RotateCcwIcon,
  TrashIcon,
} from '../ui';
import { keychainBodyKey, resetWhereKey } from './format';

export const ResetKeysDialog = memo(function ResetKeysDialog() {
  const t = useT();
  const plan = useSlice('ui.chat_shell', (s) => s?.reset_plan ?? 'in_place');
  const os = useSlice('ui.chat_shell', (s) => s?.os ?? 'linux');
  const open = useSlice('ui.chat_relogin', (r) => r?.keychain.reset_open ?? false);
  const busy = useSlice('ui.chat_relogin', (r) => r?.keychain.reset_busy ?? false);
  const failed = useSlice('ui.chat_relogin', (r) => r?.keychain.reset_failed ?? false);

  const close = () => {
    if (busy) return;
    void rpc('ui.chat_reset_close').catch(() => {});
  };

  const confirm = () => {
    if (busy) return;
    void rpc('ui.chat_reset_confirm').catch(() => {});
  };

  return (
    <Modal open={open} width={400} locked={busy} closeLabel={t('chKcResetCancel')} onClose={close}>
      <div
        data-ui="chat-keys-reset"
        data-state={busy ? 'working' : failed ? 'failed' : 'ready'}
        className="ch-del-stack"
      >
        <div className="ch-del-ico">
          <RotateCcwIcon size={20} />
        </div>
        <h3 className="ch-card__title">{t('chKcResetTitle')}</h3>
        <div className="ch-reset-lost">
          <TrashIcon size={15} />
          <span>{t('chKcResetLost')}</span>
        </div>
        <ul className="ch-reset-list">
          <li>
            <CloudIcon size={15} />
            <span>{t('chKcResetBack')}</span>
          </li>
          <li>
            <ClockIcon size={15} />
            <span>{t('chKcResetHistory')}</span>
          </li>
          <li>
            <EyeOffIcon size={15} />
            <span>{t('chKcResetHidden')}</span>
          </li>
          <li>
            <MonitorSmartphoneIcon size={15} />
            <span>{t('chKcResetOthers')}</span>
          </li>
          <li>
            <KeyRoundIcon size={15} />
            <span data-ui="chat-keys-reset-where">{t(resetWhereKey(plan, os))}</span>
          </li>
        </ul>
        {failed && (
          <p role="alert" className="ch-card__err">
            {t('chKcResetFailed')}
          </p>
        )}
        <div className="ch-del-acts">
          <Button
            variant="danger"
            size="md"
            data-ui="chat-keys-reset-confirm"
            disabled={busy}
            icon={busy ? <LoaderIcon size={14} /> : undefined}
            onClick={confirm}
          >
            {t(busy ? 'chKcResetWorking' : 'chKcResetConfirm')}
          </Button>
          <Button variant="default" size="md" disabled={busy} onClick={close}>
            {t('chKcResetCancel')}
          </Button>
        </div>
      </div>
    </Modal>
  );
});

export const KeychainCard = memo(function KeychainCard({
  reason,
  onSkip,
}: {
  reason: 'keychain_denied' | 'keychain_unavailable';
  onSkip?: () => void;
}) {
  const t = useT();
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const storage = useSlice('ui.chat_shell', (s) => s?.key_storage ?? 'os');
  const os = useSlice('ui.chat_shell', (s) => s?.os ?? 'linux');
  const retries = useSlice('ui.chat_relogin', (r) => r?.keychain.retries ?? 0);
  const pending = useSlice('ui.chat_relogin', (r) => r?.keychain.pending ?? false);
  const failed = useSlice('ui.chat_relogin', (r) => r?.keychain.failed ?? false);

  const unavailable = reason === 'keychain_unavailable';
  const retry = () => {
    if (pending) return;
    void rpc('ui.chat_keychain_retry').catch(() => {});
  };

  return (
    <div data-ui="chat-keychain" data-reason={reason} className="ch-card">
      {visible && perf === 'beauty' && (
        <div
          aria-hidden="true"
          className="ch-card__bloom"
          style={{
            background: 'radial-gradient(ellipse, rgb(var(--warn) / 0.16) 0%, transparent 70%)',
          }}
        />
      )}
      <div className="ch-card__body">
        <div className="ch-card__ico ch-card__ico--warn">
          <KeyRoundIcon size={20} />
        </div>
        <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
          <p className="ch-card__title">{t(unavailable ? 'chKcUnavailTitle' : 'chKcTitle')}</p>
          <p className="ch-card__sub">{t(keychainBodyKey(reason, storage, os))}</p>
          <p className="ch-card__hint">{t('chReloginMusicStays')}</p>
        </div>
        {(retries > 0 || failed) && !pending && (
          <p role="status" className="ch-card__note">
            {t(failed ? 'chKcFailed' : unavailable ? 'chKcUnavailAgain' : 'chKcAgain')}
          </p>
        )}
        <Button
          variant="default"
          size="md"
          disabled={pending}
          icon={pending ? <LoaderIcon size={14} /> : <RefreshIcon size={14} />}
          onClick={retry}
          style={{ width: '100%' }}
        >
          {t(pending ? (unavailable ? 'chKcUnavailAsking' : 'chKcAsking') : 'chReloginRetry')}
        </Button>
        <button
          type="button"
          data-ui="chat-keys-reset-open"
          onClick={() => void rpc('ui.chat_reset_open').catch(() => {})}
          className="ch-card__link"
        >
          {t(storage === 'file' ? 'chKcResetOpenFile' : 'chKcResetOpen')}
        </button>
        {onSkip && (
          <Button
            variant="ghost"
            size="md"
            data-ui="chat-keychain-skip"
            icon={<LogInIcon size={14} />}
            onClick={onSkip}
            style={{ width: '100%' }}
          >
            {t('chKcSkip')}
          </Button>
        )}
      </div>
      <ResetKeysDialog />
    </div>
  );
});
