import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { KeychainReason, KeyStorage } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { KeyRoundIcon, LoaderIcon, LogInIcon, RefreshIcon } from '../ui';
import { ResetKeysDialog } from './ResetKeysDialog';
import './KeychainCard.css';

type OsKind = 'mac' | 'win' | 'linux';

function desktopOs(): OsKind {
  if (typeof navigator === 'undefined') return 'linux';
  const p = navigator.platform.toLowerCase();
  if (p.includes('mac')) return 'mac';
  if (p.includes('win')) return 'win';
  return 'linux';
}

function bodyKey(reason: KeychainReason, storage: KeyStorage, os: OsKind): MessageKey {
  if (reason === 'unavailable') {
    if (storage === 'file') return 'kcUnavailFile';
    if (os === 'mac') return 'kcUnavailMac';
    if (os === 'win') return 'kcUnavailWin';
    return 'kcUnavailLinux';
  }
  if (os === 'mac') return 'kcDeniedMac';
  if (os === 'win') return 'kcDeniedWin';
  return 'kcDeniedLinux';
}

let retryCount = 0;

export const KeychainCard = memo(function KeychainCard({
  reason,
  onResolved,
  onSkip,
}: {
  reason: KeychainReason;
  onResolved?: () => void;
  onSkip?: () => void;
}) {
  const t = useT();
  const storage = useSlice('chat.status', (s) => s?.key_storage ?? 'os');
  const [pending, setPending] = useState(false);
  const [failed, setFailed] = useState(false);
  const [resetting, setResetting] = useState(false);
  const os = desktopOs();
  const dataReason = reason === 'unavailable' ? 'keychain_unavailable' : 'keychain_denied';

  const retry = () => {
    if (pending) return;
    retryCount += 1;
    setFailed(false);
    setPending(true);
    void rpc('chat.retry_keychain')
      .then(() => {
        setPending(false);
        onResolved?.();
      })
      .catch(() => {
        setPending(false);
        setFailed(true);
      });
  };

  return (
    <div data-ui="chat-keychain" data-reason={dataReason} className="kc-card">
      <div className="kc-bloom" aria-hidden="true" />
      <div className="kc-inner">
        <div className="kc-icon">
          <KeyRoundIcon size={20} />
        </div>
        <div>
          <p className="kc-title">
            {t(reason === 'unavailable' ? 'kcUnavailTitle' : 'kcDeniedTitle')}
          </p>
          <p className="kc-body" style={{ marginTop: 6 }}>
            {t(bodyKey(reason, storage, os))}
          </p>
          <p className="kc-note" style={{ marginTop: 6 }}>
            {t('kcMusicStays')}
          </p>
        </div>

        {(retryCount > 0 || failed) && !pending && (
          <p role="status" className="kc-banner">
            {t(failed ? 'kcFailed' : reason === 'unavailable' ? 'kcUnavailAgain' : 'kcDeniedAgain')}
          </p>
        )}

        <button
          type="button"
          onClick={retry}
          disabled={pending}
          aria-busy={pending}
          className="kc-btn"
        >
          {pending ? <LoaderIcon size={14} className="kc-spin" /> : <RefreshIcon size={14} />}
          {t(
            pending ? (reason === 'unavailable' ? 'kcUnavailAsking' : 'kcDeniedAsking') : 'kcRetry',
          )}
        </button>

        <button
          type="button"
          data-ui="chat-keys-reset-open"
          onClick={() => setResetting(true)}
          className="kc-link"
        >
          {t(storage === 'file' ? 'kcResetOpenFile' : 'kcResetOpen')}
        </button>

        {onSkip && (
          <button
            type="button"
            data-ui="chat-keychain-skip"
            onClick={onSkip}
            className="kc-btn kc-btn--ghost"
          >
            <LogInIcon size={14} />
            {t('kcSkip')}
          </button>
        )}
      </div>

      <ResetKeysDialog open={resetting} onClose={() => setResetting(false)} onDone={onResolved} />
    </div>
  );
});
