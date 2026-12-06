import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, usePageVisible, useSlice, useVisibleInterval } from '../core';
import type { QrError, QrMode } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useLang, useT } from '../i18n';
import { CheckIcon, CloseIcon, Modal, OpenExternalIcon, RefreshIcon, SmartphoneIcon } from '../ui';
import { KeychainCard } from './KeychainCard';
import { QrCode } from './QrCode';
import './QrLinkSheet.css';

const ANDROID_URL = 'https://scnative.dev/android';

function iosHelpUrl(lang: string): string {
  return lang === 'ru'
    ? 'https://docs.scnative.dev/ru/install/ios'
    : 'https://docs.scnative.dev/install/ios';
}

function qrErrorLabel(
  error: QrError | null,
  t: (k: MessageKey, v?: Record<string, string | number>) => string,
): string {
  if (!error) return t('qrFailed');
  if (error.kind === 'sign_in_required') return t('qrSignInRequired');
  if (error.kind === 'limited') {
    return t('auErrLimitedDesc', { seconds: error.retryAfterS ?? 60 });
  }
  if (error.kind === 'unreachable') return t('auErrServerDesc');
  return error.message || t('qrFailed');
}

const QrCountdown = memo(function QrCountdown({ expiresAt }: { expiresAt: number }) {
  const t = useT();
  const compute = useCallback(
    () => Math.max(0, Math.floor((expiresAt - Date.now()) / 1000)),
    [expiresAt],
  );
  const [sec, setSec] = useState(compute);

  useEffect(() => {
    setSec(compute());
  }, [compute]);

  useVisibleInterval(
    true,
    () => {
      setSec(compute());
    },
    1000,
  );

  return <span className="qr-sheet__timer">{t('qrExpiresIn', { seconds: sec })}</span>;
});

const QrSheetBody = memo(function QrSheetBody({
  mode,
  onClose,
}: {
  mode: QrMode;
  onClose: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const status = useSlice('link.qr', (s) => s?.status ?? 'idle');
  const matrix = useSlice('link.qr', (s) => s?.matrix ?? null);
  const expiresAt = useSlice('link.qr', (s) => s?.expiresAt ?? null);
  const keychain = useSlice('link.qr', (s) => s?.keychain ?? null);
  const error = useSlice('link.qr', (s) => s?.error ?? null);
  const checking = useSlice('chat.status', (s) => s?.checking ?? false);

  const start = (plain = false) => {
    void rpc('link.qr_start', { mode, plain }).catch(() => {});
  };

  return (
    <>
      {(status === 'creating' || status === 'idle') && (
        <div className="qr-sheet__loading">
          <div className="qr-sheet__spinner" />
          <p className="qr-sheet__muted">{checking ? t('auChecking') : t('qrPreparing')}</p>
          {checking && (
            <button type="button" onClick={onClose} className="qr-sheet__cancel">
              {t('cancel')}
            </button>
          )}
        </div>
      )}

      {status === 'keychain' && keychain && (
        <KeychainCard
          reason={keychain}
          onResolved={() => start(false)}
          onSkip={() => start(true)}
        />
      )}

      {status === 'pending' && matrix && (
        <div className="qr-sheet__pending">
          <ProfileScope id="qr-canvas">
            <QrCode matrix={matrix} size={260} />
          </ProfileScope>
          {expiresAt !== null && (
            <ProfileScope id="qr-countdown">
              <QrCountdown expiresAt={expiresAt} />
            </ProfileScope>
          )}
        </div>
      )}

      {status === 'claimed' && (
        <div className="qr-sheet__claimed">
          <div className="qr-sheet__ok">
            <CheckIcon size={24} />
          </div>
          <p className="qr-sheet__ok-text">
            {mode === 'pull' ? t('qrPullSuccess') : t('qrPushSuccess')}
          </p>
        </div>
      )}

      {status === 'failed' && (
        <div className="qr-sheet__failed">
          <p className="qr-sheet__err">{qrErrorLabel(error, t)}</p>
          <button type="button" onClick={() => start(false)} className="qr-sheet__retry">
            <RefreshIcon size={12} />
            {t('qrRetry')}
          </button>
        </div>
      )}

      {status !== 'claimed' && status !== 'keychain' && !checking && (
        <div className="qr-sheet__foot">
          <span>{t('qrNoPhoneApp')}</span>
          <button
            type="button"
            onClick={() => void rpc('opener.open_url', { url: ANDROID_URL }).catch(() => {})}
            className="qr-sheet__link"
          >
            {t('qrGetAndroid')}
            <OpenExternalIcon size={11} />
          </button>
          <span className="qr-sheet__dot">·</span>
          <button
            type="button"
            onClick={() => void rpc('opener.open_url', { url: iosHelpUrl(lang) }).catch(() => {})}
            className="qr-sheet__link"
          >
            {t('qrGetIos')}
            <OpenExternalIcon size={11} />
          </button>
        </div>
      )}
    </>
  );
});

export const QrLinkSheet = memo(function QrLinkSheet({
  open,
  mode,
  onClose,
}: {
  open: boolean;
  mode: QrMode;
  onClose: () => void;
}) {
  const t = useT();
  const visible = usePageVisible();

  useEffect(() => {
    if (open && visible) {
      void rpc('link.qr_start', { mode, plain: false }).catch(() => {});
      return () => {
        void rpc('link.qr_stop').catch(() => {});
      };
    }
    return undefined;
  }, [open, mode, visible]);

  return (
    <Modal open={open} closeLabel={t('close')} onClose={onClose} width={430} bare zIndex={100}>
      <div className="qr-sheet">
        <div className="qr-sheet__glow" aria-hidden="true" />
        <button type="button" className="qr-sheet__close" aria-label={t('close')} onClick={onClose}>
          <CloseIcon size={14} />
        </button>
        <div className="qr-sheet__head">
          <div className="qr-sheet__tile">
            <SmartphoneIcon size={20} />
          </div>
          <h2 className="qr-sheet__title">{t(mode === 'pull' ? 'qrPullTitle' : 'qrPushTitle')}</h2>
          <p className="qr-sheet__sub">
            {t(mode === 'pull' ? 'qrPullSubtitle' : 'qrPushSubtitle')}
          </p>
        </div>
        <QrSheetBody mode={mode} onClose={onClose} />
      </div>
    </Modal>
  );
});
