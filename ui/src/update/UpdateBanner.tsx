import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { CloseIcon, SparklesIcon } from '../ui';
import './UpdateBanner.css';

function stripV(version: string): string {
  return version.replace(/^v/, '');
}

export const UpdateBanner = memo(function UpdateBanner({
  onOpenModal,
}: {
  onOpenModal: () => void;
}) {
  const t = useT();
  const status = useSlice('updater.status', (u) => u);
  const release = status?.release ?? null;
  const skipped = status?.skipped_version ?? null;
  const show = Boolean(status?.prompt && release && !release.force && skipped !== release.version);

  const onSkip = useCallback(() => {
    if (!release) return;
    void rpc('updater.skip_version', { version: release.version }).catch(() => {});
  }, [release]);

  const onDismiss = useCallback(() => {
    void rpc('updater.dismiss').catch(() => {});
  }, []);

  if (!show || !release) return null;

  return (
    <div className="up-banner" data-ui="update-banner" role="status">
      <span className="up-banner__ico" aria-hidden="true">
        <SparklesIcon size={14} />
      </span>
      <div className="up-banner__copy">
        <span className="up-banner__title">
          {t('upAvailable')} v{stripV(release.version)}
        </span>
        {release.title && <span className="up-banner__sub">{release.title}</span>}
      </div>
      <div className="up-banner__acts">
        <button type="button" className="up-banner__primary" onClick={onOpenModal}>
          {t('stUpdatesInstall')}
        </button>
        <button type="button" className="up-banner__skip" onClick={onSkip}>
          {t('upSkipVersion')}
        </button>
        <button
          type="button"
          className="up-banner__close"
          aria-label={t('close')}
          onClick={onDismiss}
        >
          <CloseIcon size={12} />
        </button>
      </div>
    </div>
  );
});
