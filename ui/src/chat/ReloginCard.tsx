import { memo, useEffect, useMemo, useRef, useState } from 'react';
import { PROVIDER_LABEL, ProviderGlyph, type ProviderId } from '../auth/ProviderGlyphs';
import { rpc, usePageVisible, useSlice } from '../core';
import type { AccountView, LoginError, LoginStage } from '../core/gen/rpc';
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

const OAUTH_PROVIDERS = new Set<ProviderId>(['discord', 'telegram', 'google', 'apple']);
const ALL_PROVIDERS = new Set<ProviderId>(['soundcloud', 'discord', 'telegram', 'google', 'apple']);

export type LinkedReloginMethod = {
  id: ProviderId;
  handle: string | null;
};

function isOAuthProvider(value: string): value is ProviderId {
  return OAUTH_PROVIDERS.has(value as ProviderId);
}

function isProviderId(value: string | null | undefined): value is ProviderId {
  return typeof value === 'string' && ALL_PROVIDERS.has(value as ProviderId);
}

function providerLabel(provider: string): string {
  return isProviderId(provider) ? PROVIDER_LABEL[provider] : provider;
}

export function linkedReloginMethods(
  account: AccountView | null | undefined,
): LinkedReloginMethod[] {
  if (!account?.loaded) return [];
  const out: LinkedReloginMethod[] = [];
  const seen = new Set<ProviderId>();
  if (account.sc_connected) {
    seen.add('soundcloud');
    out.push({ id: 'soundcloud', handle: account.sc_username ?? null });
  }
  const enabled = new Set(account.enabled_providers);
  for (const item of account.providers) {
    if (item.provider === 'soundcloud') continue;
    if (!isOAuthProvider(item.provider)) continue;
    if (!enabled.has(item.provider)) continue;
    if (seen.has(item.provider)) continue;
    seen.add(item.provider);
    out.push({ id: item.provider, handle: item.username ?? item.display_name ?? null });
  }
  return out;
}

function failureCopy(
  error: LoginError,
  t: (k: MessageKey, v?: Record<string, string | number>) => string,
): { title: string; desc: string } {
  if (error.message?.toLowerCase().includes('same account linked')) {
    return { title: t('chReloginErrWrongAccount'), desc: t('chReloginErrWrongAccountDesc') };
  }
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
  provider,
  url,
  hint,
  onReopen,
  onCancel,
}: {
  stage: LoginStage | null;
  provider: string | null;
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

  const stepText =
    !stage && provider
      ? t('chReloginStepWaitingWith', { provider: providerLabel(provider) })
      : t(STEP_KEY[stage ?? 'waiting']);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 12 }}>
      <div className="ch-spin" />
      <p className="ch-card__hint">{stepText}</p>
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
  const account = useSlice('auth.account', (a) => a);
  const [lastProvider, setLastProvider] = useState<ProviderId | null>(null);
  const refreshed = useRef(false);

  useEffect(() => {
    if (!account?.loaded && !refreshed.current) {
      refreshed.current = true;
      void rpc('auth.account_refresh').catch(() => {});
    }
  }, [account?.loaded]);

  const linkedMethods = useMemo(() => linkedReloginMethods(account), [account]);

  const phase = login?.phase ?? 'idle';
  const polling = phase === 'starting' || phase === 'waiting' || phase === 'stalled';
  const done = phase === 'done';
  const loadingMethods = !account?.loaded && phase === 'idle';
  const failure = phase === 'failed' && login?.error ? failureCopy(login.error, t) : null;
  const hint = login?.browser_failed
    ? t('chBrowserFailed')
    : login?.callback_slow
      ? t('chCallbackSlow')
      : null;

  const start = (id: ProviderId) => {
    setLastProvider(id);
    void rpc('chat.login_begin', { provider: id }).catch(() => {});
  };
  const cancel = () => void rpc('chat.login_cancel').catch(() => {});
  const reopen = () => void rpc('ui.chat_relogin_reopen').catch(() => {});

  const retryProvider: ProviderId | null =
    lastProvider ??
    (isProviderId(login?.provider) ? login.provider : null) ??
    linkedMethods[0]?.id ??
    null;
  const otherMethods =
    retryProvider && linkedMethods.length >= 2
      ? linkedMethods.filter((m) => m.id !== retryProvider)
      : [];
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

        {done ? null : loadingMethods ? (
          <div className="ch-spin" />
        ) : polling ? (
          <ReloginProgress
            stage={login?.stage ?? null}
            provider={login?.provider ?? lastProvider}
            url={login?.url ?? null}
            hint={hint}
            onReopen={reopen}
            onCancel={cancel}
          />
        ) : failure ? (
          <div className="ch-card__actions">
            <div className="ch-card__err">
              <p style={{ margin: 0, fontWeight: 600 }}>{failure.title}</p>
              {failure.desc && <p style={{ margin: '4px 0 0', opacity: 0.7 }}>{failure.desc}</p>}
            </div>
            {retryProvider && (
              <Button
                variant="default"
                size="md"
                icon={<RefreshIcon size={14} />}
                onClick={() => start(retryProvider)}
                style={{ width: '100%' }}
              >
                {t('chReloginRetry')}
              </Button>
            )}
            {otherMethods.map((m) => (
              <Button
                key={m.id}
                variant="default"
                size="md"
                icon={<ProviderGlyph provider={m.id} size={16} />}
                onClick={() => start(m.id)}
                style={{ width: '100%' }}
              >
                {t('chReloginConfirmWith', { provider: PROVIDER_LABEL[m.id] })}
              </Button>
            ))}
          </div>
        ) : linkedMethods.length === 0 ? (
          <div className="ch-card__actions">
            <div className="ch-card__err">
              <p style={{ margin: 0, fontWeight: 600 }}>{t('chSetUnavailable')}</p>
            </div>
            <Button
              variant="default"
              size="md"
              icon={<RefreshIcon size={14} />}
              onClick={() => void rpc('auth.account_refresh').catch(() => {})}
              style={{ width: '100%' }}
            >
              {t('chReloginRetry')}
            </Button>
          </div>
        ) : (
          <div className="ch-card__actions">
            {linkedMethods.map((m, idx) => (
              <Button
                key={m.id}
                variant={idx === 0 ? 'primary' : 'default'}
                size="md"
                icon={<ProviderGlyph provider={m.id} size={16} />}
                onClick={() => start(m.id)}
                style={{ width: '100%' }}
              >
                {t('chReloginConfirmWith', { provider: PROVIDER_LABEL[m.id] })}
              </Button>
            ))}
          </div>
        )}
      </div>
    </div>
  );
});
