import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { UpdateRelease } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CloseIcon, Modal, SparklesIcon } from '../ui';
import { ReleaseNotes } from './ReleaseNotes';
import { UpdateActions } from './UpdateActions';
import './UpdateChecker.css';
import './UpdateActions.css';

function stripV(version: string): string {
  return version.replace(/^v/, '');
}

function sameRelease(a: UpdateRelease | null, b: UpdateRelease | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.version === b.version && a.title === b.title && a.notes === b.notes;
}

const UpdateCheckerOpen = memo(function UpdateCheckerOpen() {
  const t = useT();
  const [currentVersion, setCurrentVersion] = useState('');
  const release = useSlice('updater.status', (u) => u?.release ?? null, sameRelease);
  const locked = useSlice(
    'updater.status',
    (u) => u?.phase.name === 'installing' || u?.phase.name === 'ready',
  );

  useEffect(() => {
    void rpc('app.info')
      .then((info) => setCurrentVersion(info.version))
      .catch(() => {});
  }, []);

  const dismiss = useCallback(() => {
    if (locked) return;
    void rpc('updater.dismiss').catch(() => {});
  }, [locked]);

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
        <button
          type="button"
          onClick={dismiss}
          disabled={locked}
          aria-label={t('close')}
          className="up-close"
        >
          <CloseIcon size={14} />
        </button>
      </div>

      {release.title && <p className="up-rel-title">{release.title}</p>}
      {release.notes && (
        <ProfileScope id="update-notes">
          <ReleaseNotes body={release.notes} />
        </ProfileScope>
      )}
      <UpdateActions manual={release.manual} onDismiss={dismiss} />
    </Modal>
  );
});

export const UpdateChecker = memo(function UpdateChecker() {
  const open = useSlice('updater.status', (u) => Boolean(u?.prompt && u.release));
  if (!open) return null;
  return (
    <ProfileScope id="update-checker">
      <UpdateCheckerOpen />
    </ProfileScope>
  );
});
