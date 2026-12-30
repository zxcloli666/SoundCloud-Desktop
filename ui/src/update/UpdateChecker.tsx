import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { UpdateRelease } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CloseIcon, Modal, SparklesIcon } from '../ui';
import { ReleaseNotes } from './ReleaseNotes';
import { UpdateActions } from './UpdateActions';
import { UpdateBanner } from './UpdateBanner';
import './UpdateChecker.css';
import './UpdateActions.css';

function stripV(version: string): string {
  return version.replace(/^v/, '');
}

function sameRelease(a: UpdateRelease | null, b: UpdateRelease | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.version === b.version &&
    a.title === b.title &&
    a.notes === b.notes &&
    Boolean(a.force) === Boolean(b.force)
  );
}

const UpdateCheckerOpen = memo(function UpdateCheckerOpen({
  onCloseModal,
}: {
  onCloseModal: () => void;
}) {
  const t = useT();
  const [currentVersion, setCurrentVersion] = useState('');
  const release = useSlice('updater.status', (u) => u?.release ?? null, sameRelease);
  const installing = useSlice(
    'updater.status',
    (u) => u?.phase.name === 'installing' || u?.phase.name === 'ready',
  );
  const locked = installing || Boolean(release?.force);

  useEffect(() => {
    void rpc('app.info')
      .then((info) => setCurrentVersion(info.version))
      .catch(() => {});
  }, []);

  const dismiss = useCallback(() => {
    if (locked) return;
    onCloseModal();
    void rpc('updater.dismiss').catch(() => {});
  }, [locked, onCloseModal]);

  const skipVersion = useCallback(() => {
    if (locked || !release) return;
    onCloseModal();
    void rpc('updater.skip_version', { version: release.version }).catch(() => {});
  }, [locked, onCloseModal, release]);

  if (!release) return null;

  return (
    <Modal
      open
      closeLabel={t('close')}
      onClose={dismiss}
      width={448}
      bare
      locked={locked}
      zIndex={120}
    >
      <div className="up-head">
        <div className="up-head__left">
          <div className="up-head__tile">
            <SparklesIcon size={16} />
          </div>
          <div>
            <h2 className="up-head__title">{t('upAvailable')}</h2>
            <p className="up-head__ver">
              {currentVersion ? `${stripV(currentVersion)} → ` : ''}
              {stripV(release.version)}
            </p>
          </div>
        </div>
        {!locked && (
          <button type="button" onClick={dismiss} aria-label={t('close')} className="up-close">
            <CloseIcon size={14} />
          </button>
        )}
      </div>

      {release.title && <p className="up-rel-title">{release.title}</p>}
      {release.notes && (
        <ProfileScope id="update-notes">
          <ReleaseNotes body={release.notes} />
        </ProfileScope>
      )}
      <UpdateActions manual={release.manual} onDismiss={dismiss} />
      {!locked && (
        <div className="up-skip-row">
          <button type="button" className="up-banner__skip" onClick={skipVersion}>
            {t('upSkipVersion')}
          </button>
        </div>
      )}
    </Modal>
  );
});

export const UpdateChecker = memo(function UpdateChecker() {
  const status = useSlice('updater.status', (u) => u);
  const [modalRequested, setModalRequested] = useState(false);
  const release = status?.release ?? null;
  const activePhase =
    status?.phase.name === 'downloading' ||
    status?.phase.name === 'verifying' ||
    status?.phase.name === 'installing' ||
    status?.phase.name === 'ready' ||
    status?.phase.name === 'manual' ||
    status?.phase.name === 'error';

  useEffect(() => {
    if (!status?.prompt) setModalRequested(false);
  }, [status?.prompt]);

  if (!status?.prompt || !release) return null;
  const isSkipped = !release.force && status.skipped_version === release.version && !modalRequested;
  if (isSkipped && !activePhase) return null;

  const showModal = Boolean(release.force || modalRequested || activePhase);

  return (
    <ProfileScope id="update-checker">
      {showModal ? (
        <UpdateCheckerOpen onCloseModal={() => setModalRequested(false)} />
      ) : (
        <UpdateBanner onOpenModal={() => setModalRequested(true)} />
      )}
    </ProfileScope>
  );
});
