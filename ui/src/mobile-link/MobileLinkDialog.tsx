import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { PhonePhase } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, Modal, RefreshIcon, ShieldIcon } from '../ui';
import { AccountChip } from './AccountChip';
import { LinkSteps } from './LinkSteps';
import { PasteFallback } from './PasteFallback';
import { PhaseStatus } from './PhaseStatus';
import './MobileLink.css';
import './MobileLinkStatus.css';

function isFinal(phase: PhonePhase): boolean {
  return phase === 'completed' || phase === 'mismatch' || phase === 'failed' || phase === 'expired';
}

const MobileLinkDialogOpen = memo(function MobileLinkDialogOpen() {
  const t = useT();
  const phase = useSlice('link.phone', (s) => s?.phase ?? 'starting');
  const account = useSlice('link.phone', (s) => s?.account ?? null);
  const step = useSlice('link.phone', (s) => s?.step ?? 0);
  const minutes = useSlice('link.phone', (s) => s?.minutes ?? 0);
  const canReopen = useSlice('link.phone', (s) => s?.can_reopen ?? false);
  const browserFailed = useSlice('link.phone', (s) => s?.browser_failed ?? false);
  const pasteInvalid = useSlice('link.phone', (s) => s?.paste_invalid ?? false);

  const retryable = phase === 'mismatch' || phase === 'failed' || phase === 'expired';
  const pasteable = phase === 'waiting' || phase === 'failed' || phase === 'expired';

  const hint =
    phase === 'mismatch' && account
      ? t('mlHintMismatch', { username: account.username })
      : phase === 'waiting' && browserFailed
        ? t('mlHintBrowser')
        : phase === 'waiting'
          ? t('mlHintMinutes', { count: minutes })
          : undefined;

  const close = useCallback(() => {
    void rpc('link.phone_close').catch(() => {});
  }, []);

  const paste = useCallback(async (text: string) => {
    await rpc('link.phone_paste', { text }).catch(() => {});
  }, []);

  const clearPasteError = useCallback(() => {
    void rpc('link.phone_clear_paste_error').catch(() => {});
  }, []);

  return (
    <Modal open closeLabel={t('close')} onClose={close} width={420} bare zIndex={100}>
      <div data-ui="mobile-link" data-phase={phase} className="ml-box">
        <button type="button" onClick={close} aria-label={t('close')} className="ml-close">
          <CloseIcon size={14} />
        </button>

        <div className="ml-head">
          <span className="ml-tile">
            <ShieldIcon size={19} />
          </span>
          <h2 className="ml-title">{t('mlDialogTitle')}</h2>
          <p className="ml-desc">{t('mlDialogDesc')}</p>
        </div>

        <div className="ml-stack">
          <AccountChip account={account} />
          <LinkSteps step={step} phase={phase} />
          <PhaseStatus phase={phase} hint={hint} />

          <div className="ml-actions">
            {phase === 'waiting' && canReopen && (
              <button
                type="button"
                onClick={() => void rpc('link.phone_reopen').catch(() => {})}
                className={browserFailed ? 'ml-btn-primary' : 'ml-btn-quiet'}
              >
                {t('mlOpenAgain')}
              </button>
            )}
            {retryable && (
              <button
                type="button"
                onClick={() => void rpc('link.phone_start').catch(() => {})}
                className="ml-btn-primary"
              >
                <RefreshIcon size={12} />
                {t('mlRetry')}
              </button>
            )}
            {phase === 'completed' && (
              <button type="button" onClick={close} className="ml-btn-primary">
                {t('mlDone')}
              </button>
            )}
            {!isFinal(phase) && phase !== 'starting' && (
              <button type="button" onClick={close} className="ml-btn-quiet">
                {t('cancel')}
              </button>
            )}
          </div>

          {pasteable && (
            <PasteFallback invalid={pasteInvalid} onApply={paste} onEdit={clearPasteError} />
          )}
        </div>
      </div>
    </Modal>
  );
});

export const MobileLinkDialog = memo(function MobileLinkDialog() {
  const open = useSlice('link.phone', (s) => s?.dialog_open ?? false);
  if (!open) return null;
  return <MobileLinkDialogOpen />;
});
