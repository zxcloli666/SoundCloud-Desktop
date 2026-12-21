import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { CloseIcon, LoaderIcon, RotateCcwIcon, TrashIcon, TriangleAlertIcon } from '../../ui';
import { ConversationAvatar } from '../ConversationAvatar';
import { CameraIcon } from './mediaIcons';
import { uploadErrorKey } from './mediaUtils';
import { ProgressRing } from './ProgressRing';
import { UploadThumb } from './UploadThumb';

const GroupAvatarUploadOverlay = memo(function GroupAvatarUploadOverlay({
  uploadId,
}: {
  uploadId: string;
}) {
  const t = useT();
  const upload = useSlice(`chat_upload:${uploadId}`, (u) => u);
  if (!upload) return null;

  const failed = upload.state === 'failed';
  const waiting = upload.state === 'queued' || upload.state === 'reserved';
  const retryable = upload.failure_action === 'retry';

  return (
    <>
      <UploadThumb src={upload.thumb} round />
      <span
        className={failed ? 'ch-gav__scrim is-failed' : 'ch-gav__scrim'}
        title={failed ? t(uploadErrorKey(upload.error)) : t('chMedAvUploading')}
      >
        {failed ? (
          retryable ? (
            <button
              type="button"
              title={t('chMedTrayRetry')}
              aria-label={t('chMedTrayRetry')}
              onClick={(e) => {
                e.stopPropagation();
                void rpc('ui.chat_upload_retry', { id: uploadId }).catch(() => {});
              }}
              className="ch-gav__act"
            >
              <RotateCcwIcon size={16} />
            </button>
          ) : (
            <TriangleAlertIcon size={18} />
          )
        ) : (
          <ProgressRing fraction={upload.percent / 100} size={34} stroke={2.8} waiting={waiting} />
        )}
      </span>
      <button
        type="button"
        title={t('chMedTrayCancel')}
        aria-label={t('chMedTrayCancel')}
        onClick={(e) => {
          e.stopPropagation();
          void rpc('ui.chat_upload_cancel', { id: uploadId }).catch(() => {});
        }}
        className="ch-gav__cancel"
      >
        <CloseIcon size={10} />
      </button>
    </>
  );
});

export const GroupAvatarEdit = memo(function GroupAvatarEdit({
  convId,
  title,
  src,
  canEdit,
}: {
  convId: string;
  title: string;
  src: string | null;
  canEdit: boolean;
}) {
  const t = useT();
  const work = useSlice('ui.chat_upload_index', (idx) => idx?.avatar_by_conv[convId] ?? null);
  const mediaEnabled = useSlice('ui.chat_shell', (s) => s?.media_enabled ?? false);
  const busy = Boolean(work?.upload_id || work?.applying);
  const editable = canEdit && mediaEnabled;

  if (!editable && !busy) {
    return <ConversationAvatar kind="group" src={src} name={title} size={64} />;
  }

  return (
    <div data-ui="chat-group-avatar" className="ch-gav">
      <div className="ch-gav__ring">
        {work?.upload_id ? (
          <GroupAvatarUploadOverlay uploadId={work.upload_id} />
        ) : (
          <>
            <ConversationAvatar kind="group" src={src} name={title} size={64} />
            {work?.applying ? (
              <span className="ch-gav__scrim" title={t('chMedAvUploading')}>
                <LoaderIcon size={18} className="ch-spin" />
              </span>
            ) : (
              <button
                type="button"
                title={src ? t('chMedAvChange') : t('chMedAvSet')}
                aria-label={src ? t('chMedAvChange') : t('chMedAvSet')}
                onClick={() => void rpc('ui.chat_avatar_pick', { conv: convId }).catch(() => {})}
                className="ch-gav__pick"
              >
                <CameraIcon size={18} />
              </button>
            )}
          </>
        )}
      </div>
      {editable && src && !busy && (
        <button
          type="button"
          onClick={() => void rpc('ui.chat_avatar_clear', { conv: convId }).catch(() => {})}
          className="ch-gav__clear"
        >
          <TrashIcon size={11} />
          <span>{t('chMedAvClear')}</span>
        </button>
      )}
    </div>
  );
});
