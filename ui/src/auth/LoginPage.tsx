import { type MouseEvent, memo, type ReactNode, useCallback, useState } from 'react';
import { rpc, usePlatform, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  AlertCircleIcon,
  CheckIcon,
  ChevronRightIcon,
  CopyIcon,
  OpenExternalIcon,
  RefreshIcon,
  SmartphoneIcon,
} from '../ui';
import { AuthBackdrop } from './AuthBackdrop';
import { BrandMark } from './BrandMark';
import { KeychainCard } from './KeychainCard';
import { OfflineEntryCard } from './OfflineEntryCard';
import { oauthErrorText } from './oauthError';
import { PROVIDER_LABEL, type ProviderId } from './ProviderGlyphs';
import { QrLinkSheet } from './QrLinkSheet';
import { QuickLoginBar } from './QuickLoginBar';
import './LoginPage.css';
import './OfflineEntryCard.css';

function PrimaryButton({
  onClick,
  idle,
  children,
}: {
  onClick: () => void;
  idle: boolean;
  children: ReactNode;
}) {
  return (
    <button type="button" onClick={onClick} className="au-cta">
      {idle && <span aria-hidden="true" className="au-anim au-cta__shine" />}
      <span className="au-cta__label">{children}</span>
    </button>
  );
}

const LoginBrand = memo(function LoginBrand() {
  const t = useT();
  const polling = useSlice(
    'login.state',
    (s) => s?.phase === 'starting' || s?.phase === 'waiting' || s?.phase === 'stalled',
  );
  return <BrandMark subtitle={polling ? t('auSigningIn') : t('auTagline')} />;
});

const LoginBody = memo(function LoginBody({
  onOpenQr,
  onOffline,
}: {
  onOpenQr: () => void;
  onOffline: () => void;
}) {
  const t = useT();
  const perfMode = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const phase = useSlice('login.state', (s) => s?.phase ?? 'idle');
  const stage = useSlice('login.state', (s) => s?.stage ?? null);
  const url = useSlice('login.state', (s) => s?.url ?? null);
  const error = useSlice('login.state', (s) => s?.error ?? null);
  const keychain = useSlice('login.state', (s) => s?.keychain ?? null);
  const browserFailed = useSlice('login.state', (s) => s?.browser_failed ?? false);
  const callbackSlow = useSlice('login.state', (s) => s?.callback_slow ?? false);
  const checking = useSlice('chat.status', (s) => s?.checking ?? false);
  const provPhase = useSlice('login.provider', (p) => p?.phase ?? 'idle');
  const provName = useSlice('login.provider', (p) => p?.provider ?? null);
  const provUrl = useSlice('login.provider', (p) => p?.url ?? null);
  const provErr = useSlice('login.provider', (p) => p?.error ?? null);
  const provBrowserFailed = useSlice('login.provider', (p) => p?.browser_failed ?? false);
  const [copied, setCopied] = useState(false);

  const start = (plain = false) => {
    void rpc('login.start', { plain, sealed_only: false }).catch(() => {});
  };

  const retry = () => void rpc('login.retry').catch(() => {});
  const reopen = () => void rpc('login.reopen').catch(() => {});
  const cancel = () => void rpc('login.cancel').catch(() => {});
  const reopenProv = () => void rpc('login.provider_reopen').catch(() => {});
  const cancelProv = () => void rpc('login.provider_cancel').catch(() => {});

  const polling = phase === 'starting' || phase === 'waiting' || phase === 'stalled';
  const provPolling = provPhase === 'starting' || provPhase === 'waiting';
  const errorText = phase === 'failed' && error ? oauthErrorText(error, t) : null;
  const idleAnim = perfMode !== 'light';

  if (provPolling) {
    const label = provName ? (PROVIDER_LABEL[provName as ProviderId] ?? provName) : '';
    return (
      <div className="au-poll">
        <div className="au-poll__spin" />
        <p className="au-poll__label">{t('auQuickWaiting', { provider: label })}</p>
        {provBrowserFailed && <p className="au-poll__warn">{t('auBrowserFailed')}</p>}
        {provUrl && (
          <>
            <button type="button" onClick={reopenProv} className="au-pill-btn">
              <OpenExternalIcon size={12} />
              {t('auReopenLink')}
            </button>
            <button
              type="button"
              onClick={() => {
                void navigator.clipboard?.writeText(provUrl);
                setCopied(true);
                setTimeout(() => setCopied(false), 2000);
              }}
              className="au-pill-btn"
            >
              {copied ? <CheckIcon size={12} /> : <CopyIcon size={12} />}
              {copied ? t('auCopied') : t('auCopyLink')}
            </button>
          </>
        )}
        <button type="button" onClick={cancelProv} className="au-cancel">
          {t('cancel')}
        </button>
      </div>
    );
  }

  if (provPhase === 'failed' && provErr) {
    return (
      <div className="au-stack">
        <div className="au-err-box">
          <div className="au-err-box__ic">
            <AlertCircleIcon size={20} />
          </div>
          <div>
            <p className="au-err-box__title">{t('auErrFailedTitle')}</p>
            <p className="au-err-box__desc">{provErr}</p>
          </div>
        </div>
        <QuickLoginBar />
        <button type="button" onClick={cancelProv} className="au-cancel">
          {t('cancel')}
        </button>
      </div>
    );
  }

  const stepLabel = checking
    ? t('auChecking')
    : stage === 'token'
      ? t('auStepToken')
      : stage === 'extract'
        ? t('auStepProfile')
        : stage === 'finalizing'
          ? t('auStepSession')
          : t('auStepWaiting');

  if (phase === 'keychain' && keychain) {
    return (
      <KeychainCard reason={keychain} onResolved={() => start(false)} onSkip={() => start(true)} />
    );
  }

  if (errorText) {
    return (
      <div className="au-stack">
        <div className="au-err-box">
          <div className="au-err-box__ic">
            <AlertCircleIcon size={20} />
          </div>
          <div>
            <p className="au-err-box__title">{errorText.title}</p>
            <p className="au-err-box__desc">{errorText.desc}</p>
          </div>
        </div>
        <PrimaryButton onClick={retry} idle={idleAnim}>
          <RefreshIcon size={15} />
          {t('auRetry')}
        </PrimaryButton>
        <QuickLoginBar fallback />
        <OfflineEntryCard onClick={onOffline} />
      </div>
    );
  }

  if (polling) {
    return (
      <div className="au-poll">
        <div className="au-poll__spin" />
        <p className="au-poll__label">{stepLabel}</p>
        {browserFailed && <p className="au-poll__warn">{t('auBrowserFailed')}</p>}
        {callbackSlow && !browserFailed && (
          <>
            <p className="au-poll__warn">{t('auCallbackSlow')}</p>
            <button type="button" onClick={reopen} className="au-pill-btn">
              <OpenExternalIcon size={12} />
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
            {copied ? <CheckIcon size={12} /> : <CopyIcon size={12} />}
            {copied ? t('auCopied') : t('auCopyLink')}
          </button>
        )}
        <button type="button" onClick={cancel} className="au-cancel">
          {t('cancel')}
        </button>
      </div>
    );
  }

  return (
    <div className="au-stack">
      <PrimaryButton onClick={() => start(false)} idle={idleAnim}>
        {t('auSignIn')}
        <ChevronRightIcon size={16} />
      </PrimaryButton>
      <p className="au-cta__sub">{t('auScSyncSub')}</p>
      <div className="au-sep">
        <div className="au-sep__line" />
        {t('auOrQuick')}
        <div className="au-sep__line au-sep__line--r" />
      </div>
      <QuickLoginBar />
      <button type="button" onClick={onOpenQr} className="au-qr-btn">
        <SmartphoneIcon size={14} />
        {t('qrScan')}
      </button>
      <OfflineEntryCard onClick={onOffline} />
    </div>
  );
});

export const LoginPage = memo(function LoginPage() {
  const platform = usePlatform();
  const [qrOpen, setQrOpen] = useState(false);

  const openQr = useCallback(() => setQrOpen(true), []);
  const closeQr = useCallback(() => setQrOpen(false), []);
  const enterOffline = useCallback(() => {
    void rpc('api.set_offline_bypass', { enabled: true })
      .then(() => navigate('/offline', true))
      .catch(() => {});
  }, []);

  const onDragDown = (event: MouseEvent<HTMLDivElement>) => {
    if (event.button === 0 && event.detail === 1) {
      void rpc('window.start_drag').catch(() => {});
    }
  };

  return (
    <div data-ui="page" data-page="login" className="au-page">
      <div
        className="au-drag"
        onMouseDown={platform.mobile ? undefined : onDragDown}
        onDoubleClick={
          platform.mobile ? undefined : () => void rpc('window.toggle_maximize').catch(() => {})
        }
      />
      <AuthBackdrop />
      <div className="au-card-wrap">
        <div className="au-card">
          <span aria-hidden="true" className="au-card__hair" />
          <LoginBrand />
          <div className="au-body">
            <ProfileScope id="login-body">
              <LoginBody onOpenQr={openQr} onOffline={enterOffline} />
            </ProfileScope>
          </div>
        </div>
      </div>
      <ProfileScope id="qr-sheet">
        <QrLinkSheet open={qrOpen} mode="pull" onClose={closeQr} />
      </ProfileScope>
    </div>
  );
});
