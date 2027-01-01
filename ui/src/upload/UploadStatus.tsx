import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { UploadAction, UploadProblem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import { openArtistStudio } from '../studio';
import {
  AlertCircleIcon,
  Button,
  CircleCheckIcon,
  LoaderIcon,
  LockIcon,
  OpenExternalIcon,
  RotateCcwIcon,
} from '../ui';
import './UploadStatus.css';

const PROBLEM_KEY: Record<UploadProblem, MessageKey> = {
  too_large: 'upErrTooLarge',
  format: 'upErrFormat',
  artwork: 'upErrArtwork',
  in_progress: 'upErrInProgress',
  busy: 'upErrBusy',
  invalid: 'upErrInvalid',
  sign_in: 'upErrSignIn',
  file_unreadable: 'upErrFileUnreadable',
  artwork_too_large: 'upErrArtworkTooLarge',
  network: 'upErrNetwork',
  network_after_send: 'upErrNetworkAfterSend',
  soundcloud_down_for: 'upErrSoundcloudDownFor',
  soundcloud_down: 'upErrSoundcloudDown',
  session: 'upErrSession',
  rejected: 'upErrRejected',
  failed: 'upErrFailed',
};

const ACTION_LABEL: Record<UploadAction, MessageKey> = {
  sign_in: 'syncSignIn',
  retry: 'retry',
  restart: 'upTryAgain',
};

function megabytes(bytes: number): string {
  return (bytes / (1024 * 1024)).toFixed(1);
}

type ProgressSnap = { phase: string; sent: number; total: number };
const sameProgress = (a: ProgressSnap, b: ProgressSnap) =>
  a.phase === b.phase && a.sent === b.sent && a.total === b.total;

const UploadProgressLeaf = memo(function UploadProgressLeaf({ id }: { id: string }) {
  const t = useT();
  const snap = useSlice(
    `upload:${id}`,
    (u): ProgressSnap => ({
      phase: u?.phase ?? 'sending',
      sent: u?.sent ?? 0,
      total: u?.total ?? 0,
    }),
    sameProgress,
  );
  const processing = snap.phase === 'processing';
  const ratio = snap.total > 0 ? snap.sent / snap.total : 0;
  const pct = processing ? 100 : Math.max(2, Math.round(ratio * 100));

  return (
    <ProfileScope id="upload-progress-leaf">
      <div className="up-flight-prog">
        <div className="up-flight-prog__pct">
          <span className="up-flight-sub">{processing ? t('upHandingOff') : t('upSending')}</span>
          <span className="up-pct">{Math.round(ratio * 100)}%</span>
        </div>
        <div className="up-bar">
          <div
            className={processing ? 'up-bar__fill is-pulse' : 'up-bar__fill'}
            style={{ width: `${pct}%` }}
          />
        </div>
        <div className="up-flight-meta">
          <span>
            {snap.total > 0 ? `${megabytes(snap.sent)} / ${megabytes(snap.total)} MB` : ''}
          </span>
          <span>{t('upKeepsRunning')}</span>
        </div>
      </div>
    </ProfileScope>
  );
});

const UploadInFlight = memo(function UploadInFlight({ id }: { id: string }) {
  const t = useT();
  const title = useSlice(`upload:${id}`, (u) => u?.title ?? '');
  const processing = useSlice(`upload:${id}`, (u) => u?.phase === 'processing');

  return (
    <div className="up-flight">
      <div className="up-flight__head">
        <span className="up-flight__ico">
          <LoaderIcon size={18} className="sw-spin" />
        </span>
        <div className="up-flight__titles">
          <p className="up-flight__title">{title}</p>
        </div>
      </div>
      <UploadProgressLeaf id={id} />
      {!processing && (
        <div className="up-actions">
          <Button
            variant="warn"
            size="md"
            onClick={() => void rpc('library.upload_cancel', { id }).catch(() => {})}
          >
            {t('upCancel')}
          </Button>
        </div>
      )}
    </div>
  );
});

const UploadFinished = memo(function UploadFinished({
  id,
  isPublic,
  onClose,
}: {
  id: string;
  isPublic: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const title = useSlice(`upload:${id}`, (u) => u?.title ?? '');
  const trackUrn = useSlice(`upload:${id}`, (u) => u?.track_urn ?? null);

  return (
    <div className="up-done">
      <span className="up-done__ico">
        <CircleCheckIcon size={26} />
      </span>
      <p className="up-done__title">{t('upDone', { title })}</p>
      <p className="up-done__hint">{t('upProcessingHint')}</p>
      <div className="up-done__actions">
        <Button
          variant="ghost"
          size="md"
          onClick={() => void rpc('library.upload_reset', { id }).catch(() => {})}
        >
          {t('upAnother')}
        </Button>
        {isPublic && (
          <Button
            variant="ghost"
            size="md"
            data-ui="upload-open-studio"
            icon={<OpenExternalIcon size={13} />}
            onClick={() => openArtistStudio()}
          >
            {t('studioOpenInStudio')}
          </Button>
        )}
        {trackUrn && (
          <Button
            variant="primary"
            size="md"
            onClick={() => {
              onClose();
              void rpc('library.upload_reset', { id }).catch(() => {});
              navigate(`/track/${encodeURIComponent(trackUrn)}`);
            }}
          >
            {t('upOpenTrack')}
          </Button>
        )}
      </div>
    </div>
  );
});

const UploadFailed = memo(function UploadFailed({
  id,
  onClose,
}: {
  id: string;
  onClose: () => void;
}) {
  const t = useT();
  const problem = useSlice(`upload:${id}`, (u) => u?.problem ?? 'failed');
  const action = useSlice(`upload:${id}`, (u) => u?.action ?? 'restart');
  const reason = useSlice(`upload:${id}`, (u) => u?.reason ?? null);
  const retryAfter = useSlice(`upload:${id}`, (u) => u?.retry_after ?? 0);
  const signedIn = useSlice('ui.upload_dialog', (d) => d?.signed_in_after_failure ?? false);

  const primary: UploadAction = signedIn && action === 'sign_in' ? 'retry' : action;
  const minutes = Math.max(1, Math.ceil((retryAfter ?? 0) / 60));

  const runPrimary = () => {
    if (primary === 'sign_in') {
      onClose();
      void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {});
    } else if (primary === 'retry') {
      void rpc('library.upload_retry', { id }).catch(() => {});
    } else {
      void rpc('library.upload_reset', { id }).catch(() => {});
    }
  };

  return (
    <div className="up-failed">
      <div className="up-alert" role="alert">
        <span className="up-alert__ico">
          <AlertCircleIcon size={16} />
        </span>
        <div className="up-alert__body">
          <p className="up-alert__msg">
            {t(signedIn && action === 'sign_in' ? 'upErrSignedIn' : PROBLEM_KEY[problem], {
              minutes,
            })}
          </p>
          {reason && !(signedIn && action === 'sign_in') && (
            <p className="up-alert__reason">{reason}</p>
          )}
        </div>
      </div>

      <div className="up-actions">
        <Button variant="ghost" size="md" onClick={onClose}>
          {t('close')}
        </Button>
        {primary === 'retry' && (
          <Button
            variant="ghost"
            size="md"
            onClick={() => void rpc('library.upload_reset', { id }).catch(() => {})}
          >
            {t('upOtherFile')}
          </Button>
        )}
        <Button
          variant="primary"
          size="md"
          onClick={runPrimary}
          icon={
            primary === 'sign_in' ? (
              <LockIcon size={13} />
            ) : primary === 'retry' ? (
              <RotateCcwIcon size={13} />
            ) : undefined
          }
        >
          {t(ACTION_LABEL[primary])}
        </Button>
      </div>
    </div>
  );
});

export const UploadStatus = memo(function UploadStatus({
  id,
  isPublic = true,
  onClose,
}: {
  id: string;
  isPublic?: boolean;
  onClose: () => void;
}) {
  const phase = useSlice(`upload:${id}`, (u) => u?.phase ?? 'sending');
  if (phase === 'done') return <UploadFinished id={id} isPublic={isPublic} onClose={onClose} />;
  if (phase === 'failed') return <UploadFailed id={id} onClose={onClose} />;
  return <UploadInFlight id={id} />;
});
