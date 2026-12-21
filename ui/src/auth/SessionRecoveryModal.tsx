import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { RecoveryReason } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  CheckIcon,
  CloseIcon,
  CopyIcon,
  LockIcon,
  Modal,
  OpenExternalIcon,
  PowerIcon,
  RefreshIcon,
} from '../ui';
import { oauthErrorText } from './oauthError';
import './SessionRecoveryModal.css';

const DESCRIPTION: Record<RecoveryReason, MessageKey> = {
  session: 'rcDesc',
  writes: 'rcWritesText',
  reads: 'rcReadsText',
};

const RecoveryBody = memo(function RecoveryBody({
  reason,
  busy,
  failure,
}: {
  reason: RecoveryReason;
  busy: boolean;
  failure: 'dead' | 'transient' | null;
}) {
  const t = useT();
  const phase = useSlice('login.state', (s) => s?.phase ?? 'idle');
  const stage = useSlice('login.state', (s) => s?.stage ?? null);
  const url = useSlice('login.state', (s) => s?.url ?? null);
  const error = useSlice('login.state', (s) => s?.error ?? null);
  const browserFailed = useSlice('login.state', (s) => s?.browser_failed ?? false);
  const callbackSlow = useSlice('login.state', (s) => s?.callback_slow ?? false);
  const [copied, setCopied] = useState(false);

  const polling = phase === 'starting' || phase === 'waiting' || phase === 'stalled';
  const asked = reason !== 'session';
  const loginError = phase === 'failed' && error ? oauthErrorText(error, t) : null;
  const renewError =
    failure === 'dead' ? t('rcErrDead') : failure === 'transient' ? t('rcErrTransient') : null;

  const stepLabel =
    stage === 'token'
      ? t('auStepToken')
      : stage === 'extract'
        ? t('auStepProfile')
        : stage === 'finalizing'
          ? t('auStepSession')
          : t('rcSigningIn');

  if (polling) {
    return (
      <div className="rc-busy">
        <div className="rc-spin" />
        <p className="au-poll__label">{stepLabel}</p>
        {browserFailed && <p className="au-poll__warn">{t('auBrowserFailed')}</p>}
        {callbackSlow && !browserFailed && (
          <>
            <p className="au-poll__warn">{t('auCallbackSlow')}</p>
            <button
              type="button"
              onClick={() => void rpc('login.reopen').catch(() => {})}
              className="au-pill-btn"
            >
              <OpenExternalIcon size={11} />
              {t('auReopenLink')}
            </button>
          </>
        )}
        {url && (
          <button
            type="button"
            onClick={() => {
              void navigator.clipboard?.writeText(url);
              setCopied(true);
              setTimeout(() => setCopied(false), 2000);
            }}
            className="au-pill-btn"
          >
            {copied ? <CheckIcon size={11} /> : <CopyIcon size={11} />}
            {copied ? t('rcCopied') : t('rcCopyLink')}
          </button>
        )}
        <button
          type="button"
          onClick={() => void rpc('login.cancel').catch(() => {})}
          className="au-cancel"
        >
          {t('cancel')}
        </button>
      </div>
    );
  }

  if (busy) {
    return (
      <div className="rc-busy">
        <div className="rc-spin" />
        <p className="au-poll__label">{t('rcRenewing')}</p>
      </div>
    );
  }

  return (
    <div className="rc-actions">
      {loginError ? (
        <div className="rc-err">
          <p className="rc-err__title">{loginError.title}</p>
          <p className="rc-err__desc">{loginError.desc}</p>
        </div>
      ) : (
        renewError && (
          <div className="rc-err">
            <p className="rc-err__title">{renewError}</p>
          </div>
        )
      )}

      <button
        type="button"
        onClick={() =>
          void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {})
        }
        className="rc-btn-primary"
      >
        {t(asked ? 'rcSyncSignIn' : 'rcSignIn')}
      </button>

      {asked ? (
        <button
          type="button"
          onClick={() => void rpc('auth.dismiss').catch(() => {})}
          className="rc-btn-sec"
        >
          {t('close')}
        </button>
      ) : (
        <>
          <button
            type="button"
            onClick={() => {
              void rpc('login.cancel').catch(() => {});
              void rpc('auth.renew').catch(() => {});
            }}
            className="rc-btn-sec"
          >
            <RefreshIcon size={13} />
            {t('rcRetry')}
          </button>
          <button
            type="button"
            onClick={() => {
              void rpc('auth.dismiss').catch(() => {});
              void rpc('auth.logout').catch(() => {});
            }}
            className="rc-btn-quiet"
          >
            <PowerIcon size={12} />
            {t('rcLogout')}
          </button>
        </>
      )}
    </div>
  );
});

const SessionRecoveryModalOpen = memo(function SessionRecoveryModalOpen() {
  const t = useT();
  const reason = useSlice('auth.session', (s) => s?.recovery.reason ?? 'session');
  const busy = useSlice('auth.session', (s) => s?.recovery.busy ?? false);
  const failure = useSlice('auth.session', (s) => s?.recovery.failure ?? null);
  const loginPolling = useSlice(
    'login.state',
    (s) => s?.phase === 'starting' || s?.phase === 'waiting' || s?.phase === 'stalled',
  );

  const locked = busy || loginPolling;

  useEffect(() => {
    return () => {
      void rpc('login.cancel').catch(() => {});
    };
  }, []);

  const close = () => {
    if (locked) return;
    void rpc('auth.dismiss').catch(() => {});
  };

  return (
    <Modal
      open
      closeLabel={t('close')}
      onClose={close}
      width={400}
      bare
      locked={locked}
      zIndex={100}
    >
      <div className="rc-box">
        <button
          type="button"
          disabled={locked}
          onClick={close}
          aria-label={t('close')}
          className="rc-close"
        >
          <CloseIcon size={14} />
        </button>
        <div className="rc-head">
          <div className="rc-tile">
            <LockIcon size={24} />
          </div>
          <h2 className="rc-title">{t(reason !== 'session' ? 'rcWritesTitle' : 'rcTitle')}</h2>
          <p className="rc-desc">{t(DESCRIPTION[reason])}</p>
        </div>
        <RecoveryBody reason={reason} busy={busy} failure={failure} />
      </div>
    </Modal>
  );
});

export const SessionRecoveryModal = memo(function SessionRecoveryModal() {
  const open = useSlice('auth.session', (s) =>
    Boolean(s?.logged_in && s.recovery.phase === 'modal'),
  );
  if (!open) return null;
  return <SessionRecoveryModalOpen />;
});
