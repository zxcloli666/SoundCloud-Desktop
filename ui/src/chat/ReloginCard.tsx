import { memo, useState } from 'react';
import { rpc, usePageVisible, useSlice } from '../core';
import type { LoginError, LoginStage } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  Button,
  CheckIcon,
  CopyIcon,
  OpenExternalIcon,
  RefreshIcon,
  ShieldAlertIcon,
  ShieldIcon,
} from '../ui';

const STEP_KEY: Record<LoginStage | 'waiting', MessageKey> = {
  waiting: 'chReloginStepWaiting',
  token: 'chReloginStepToken',
  extract: 'chReloginStepExtract',
  finalizing: 'chReloginStepFinalizing',
};

function failureCopy(
  error: LoginError,
  t: (k: MessageKey, v?: Record<string, string | number>) => string,
): { title: string; desc: string } {
  if (error.kind === 'unreachable') {
    return { title: t('chReloginErrUnreachable'), desc: t('chReloginErrUnreachableDesc') };
  }
  if (error.kind === 'limited') {
    return {
      title: t('chReloginErrLimited'),
      desc: t('chReloginErrLimitedDesc', { seconds: error.retry_after_s ?? 30 }),
    };
  }
  if (error.kind === 'expired') {
    return { title: t('chReloginErrExpired'), desc: error.message ?? '' };
  }
  return { title: t('chReloginErrFailed'), desc: error.message ?? '' };
}

const ReloginProgress = memo(function ReloginProgress({
  stage,
  url,
  hint,
  onReopen,
  onCancel,
}: {
  stage: LoginStage | null;
  url: string | null;
  hint: string | null;
  onReopen: () => void;
  onCancel: () => void;
}) {
  const t = useT();
  const [copied, setCopied] = useState(false);

  const copy = () => {
    if (!url) return;
    void navigator.clipboard.writeText(url).catch(() => {});
    setCopied(true);
    window.setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 12 }}>
      <div className="ch-spin" />
      <p className="ch-card__hint">{t(STEP_KEY[stage ?? 'waiting'])}</p>
      {hint && <p className="ch-card__note">{hint}</p>}
      {url && (
        <div style={{ display: 'flex', flexWrap: 'wrap', justifyContent: 'center', gap: 8 }}>
          <Button
            variant="default"
            size="xs"
            icon={<OpenExternalIcon size={12} />}
            onClick={onReopen}
          >
            {t('chReopenLink')}
          </Button>
          <Button
            variant="default"
            size="xs"
            icon={copied ? <CheckIcon size={12} /> : <CopyIcon size={12} />}
            onClick={copy}
          >
            {t(copied ? 'chCopied' : 'chCopyLink')}
          </Button>
        </div>
      )}
      <button type="button" onClick={onCancel} className="ch-card__link">
        {t('chCancel')}
      </button>
    </div>
  );
});

export const ReloginCard = memo(function ReloginCard({
  reason,
}: {
  reason: 'unbound' | 'bound_other';
}) {
  const t = useT();
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const login = useSlice('ui.chat_relogin', (l) => l);

  const phase = login?.phase ?? 'idle';
  const polling = phase === 'starting' || phase === 'waiting' || phase === 'stalled';
  const done = phase === 'done';
  const failure = phase === 'failed' && login?.error ? failureCopy(login.error, t) : null;
  const hint = login?.browser_failed
    ? t('chBrowserFailed')
    : login?.callback_slow
      ? t('chCallbackSlow')
      : null;

  const start = () => void rpc('chat.login_begin').catch(() => {});
  const cancel = () => void rpc('chat.login_cancel').catch(() => {});
  const reopen = () => void rpc('ui.chat_relogin_reopen').catch(() => {});

  const boundOther = reason === 'bound_other';

  return (
    <div data-ui="chat-relogin" className="ch-card">
      {visible && perf === 'beauty' && (
        <div
          aria-hidden="true"
          className="ch-card__bloom"
          style={{
            background: boundOther
              ? 'radial-gradient(ellipse, rgb(var(--warn) / 0.16) 0%, transparent 70%)'
              : 'radial-gradient(ellipse, var(--color-accent-glow) 0%, transparent 70%)',
          }}
        />
      )}
      <div className="ch-card__body">
        <div
          className={
            done
              ? 'ch-card__ico ch-card__ico--ok'
              : boundOther
                ? 'ch-card__ico ch-card__ico--warn'
                : 'ch-card__ico ch-card__ico--accent'
          }
        >
          {done ? (
            <CheckIcon size={20} />
          ) : boundOther ? (
            <ShieldAlertIcon size={20} />
          ) : (
            <ShieldIcon size={20} />
          )}
        </div>
        <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
          <p className="ch-card__title">
            {done ? t('chReloginDone') : t(boundOther ? 'chReloginBoundOther' : 'chReloginUnbound')}
          </p>
          {!done && <p className="ch-card__hint">{t('chReloginMusicStays')}</p>}
        </div>

        {done ? null : polling ? (
          <ReloginProgress
            stage={login?.stage ?? null}
            url={login?.url ?? null}
            hint={hint}
            onReopen={reopen}
            onCancel={cancel}
          />
        ) : failure ? (
          <div style={{ display: 'flex', width: '100%', flexDirection: 'column', gap: 10 }}>
            <div className="ch-card__err">
              <p style={{ margin: 0, fontWeight: 600 }}>{failure.title}</p>
              {failure.desc && <p style={{ margin: '4px 0 0', opacity: 0.7 }}>{failure.desc}</p>}
            </div>
            <Button variant="default" size="md" icon={<RefreshIcon size={14} />} onClick={start}>
              {t('chReloginRetry')}
            </Button>
          </div>
        ) : (
          <Button variant="primary" size="md" onClick={start} style={{ width: '100%' }}>
            {t('chReloginConfirm')}
          </Button>
        )}
      </div>
    </div>
  );
});
