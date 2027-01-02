import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { CloseIcon, SparklesIcon } from '../ui';
import './UpdateBanner.css';

function stripV(version: string): string {
  return version.replace(/^v/, '');
}

function isRedundantTitle(title: string, version: string): boolean {
  const norm = title.trim().toLowerCase();
  const ver = version.toLowerCase();
  return (
    !norm ||
    norm === ver ||
    norm === `v${ver}` ||
    norm === `release ${ver}` ||
    norm === `release v${ver}`
  );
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

  const version = stripV(release.version);
  const sub = release.title?.trim() ?? '';
  const showSub = !isRedundantTitle(sub, version);

  return (
    <div className="up-banner" data-ui="update-banner" role="status">
      <div className="up-banner__head">
        <span className="up-banner__ico" aria-hidden="true">
          <SparklesIcon size={15} />
        </span>
        <div className="up-banner__copy">
          <div className="up-banner__title-row">
            <span className="up-banner__title">{t('upAvailable')}</span>
            <span className="up-banner__ver">v{version}</span>
          </div>
          {showSub && <span className="up-banner__sub">{sub}</span>}
        </div>
        <button
          type="button"
          className="up-banner__close"
          aria-label={t('close')}
          onClick={onDismiss}
        >
          <CloseIcon size={12} />
        </button>
      </div>
      <div className="up-banner__acts">
        <button type="button" className="up-banner__primary" onClick={onOpenModal}>
          {t('stUpdatesInstall')}
        </button>
        <button type="button" className="up-banner__skip" onClick={onSkip}>
          {t('upSkipVersion')}
        </button>
      </div>
    </div>
  );
});
