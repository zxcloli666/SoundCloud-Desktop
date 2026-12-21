import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { CloseIcon, RotateCcwIcon, TriangleAlertIcon } from '../../ui';
import { MotionImage } from './MotionImage';
import { uploadErrorKey } from './mediaUtils';
import { ProgressRing } from './ProgressRing';
import { UploadThumb } from './UploadThumb';

const StagedTileInner = memo(function StagedTileInner({ id }: { id: string }) {
  const t = useT();
  const upload = useSlice(`chat_upload:${id}`, (u) => u);
  if (!upload) return null;

  const failed = upload.state === 'failed';
  const done = upload.state === 'uploaded' || upload.state === 'committed';
  const waiting = upload.state === 'queued' || upload.state === 'reserved';
  const retryable = upload.failure_action === 'retry';

  return (
    <div
      data-ui="chat-staged-tile"
      data-state={upload.state}
      className={failed ? 'ch-staged-tile is-failed' : 'ch-staged-tile'}
    >
      <UploadThumb src={upload.thumb} />
      {upload.motion && <MotionImage src={upload.motion} cover />}
      {!done && !failed && (
        <span className="ch-staged-tile__scrim">
          <ProgressRing fraction={upload.percent / 100} size={24} stroke={2.4} waiting={waiting} />
        </span>
      )}
      {failed && (
        <span className="ch-staged-tile__scrim is-failed" title={t(uploadErrorKey(upload.error))}>
          {retryable ? (
            <button
              type="button"
              title={t('chMedCompRetry')}
              aria-label={t('chMedCompRetry')}
              onClick={() => void rpc('ui.chat_upload_retry', { id }).catch(() => {})}
              className="ch-staged-tile__retry"
            >
              <RotateCcwIcon size={13} />
            </button>
          ) : (
            <TriangleAlertIcon size={15} />
          )}
        </span>
      )}
      <button
        type="button"
        title={t('chMedCompRemove')}
        aria-label={t('chMedCompRemove')}
        onClick={() => void rpc('ui.chat_upload_cancel', { id }).catch(() => {})}
        className="ch-staged-tile__remove"
      >
        <CloseIcon size={10} />
      </button>
    </div>
  );
});

export const StagedTile = memo(function StagedTile({ id }: { id: string }) {
  return (
    <ProfileScope id={`chat-staged-tile:${id}`}>
      <StagedTileInner id={id} />
    </ProfileScope>
  );
});
