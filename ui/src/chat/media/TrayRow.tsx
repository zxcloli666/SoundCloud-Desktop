import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatTrayMetaView } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { CloseIcon, TriangleAlertIcon } from '../../ui';
import { FailureAction } from './FailureAction';
import { uploadErrorKey } from './mediaUtils';
import { ProgressRing } from './ProgressRing';
import { UploadThumb } from './UploadThumb';

const TrayRowInner = memo(function TrayRowInner({
  meta,
  showChatTitle,
}: {
  meta: ChatTrayMetaView;
  showChatTitle: boolean;
}) {
  const t = useT();
  const upload = useSlice(`chat_upload:${meta.id}`, (u) => u);
  if (!upload) return null;

  const isAvatar = meta.kind === 'avatar';
  const isBackdrop = meta.kind === 'backdrop';
  const failed = upload.state === 'failed';
  const done = upload.state === 'uploaded' || upload.state === 'committed';
  const waiting = upload.state === 'queued' || upload.state === 'reserved';

  const label = isAvatar
    ? t('chMedRowAvatar')
    : isBackdrop
      ? t('chMedRowBackdrop')
      : t('chMedRowImage');

  const sub = failed
    ? t(uploadErrorKey(upload.error))
    : done
      ? t('chMedRowDone')
      : waiting
        ? t('chMedRowQueued')
        : `${upload.percent}%`;

  return (
    <div
      data-ui="chat-upload-row"
      data-state={upload.state}
      className={failed ? 'ch-tray-row is-failed' : 'ch-tray-row'}
    >
      <div className={isAvatar ? 'ch-tray-row__thumb is-round' : 'ch-tray-row__thumb'}>
        <UploadThumb src={upload.thumb} round={isAvatar} />
        {!done && !failed && (
          <span className={isAvatar ? 'ch-tray-row__scrim is-round' : 'ch-tray-row__scrim'}>
            <ProgressRing
              fraction={upload.percent / 100}
              size={22}
              stroke={2.2}
              waiting={waiting}
            />
          </span>
        )}
        {failed && (
          <span
            className={
              isAvatar ? 'ch-tray-row__scrim is-failed is-round' : 'ch-tray-row__scrim is-failed'
            }
          >
            <TriangleAlertIcon size={13} />
          </span>
        )}
      </div>

      <div className="ch-tray-row__meta">
        <div className="ch-tray-row__title">
          <span>{label}</span>
          {showChatTitle && meta.chat_title && (
            <span className="ch-tray-row__chat">· {meta.chat_title}</span>
          )}
        </div>
        <div className={failed ? 'ch-tray-row__sub is-failed' : 'ch-tray-row__sub'}>{sub}</div>
      </div>

      <div className="ch-tray-row__acts">
        {failed && (
          <FailureAction
            action={upload.failure_action}
            onRetry={() => void rpc('ui.chat_upload_retry', { id: meta.id }).catch(() => {})}
            compact
          />
        )}
        {!done && (
          <button
            type="button"
            title={t('chMedTrayCancel')}
            aria-label={t('chMedTrayCancel')}
            onClick={() => void rpc('ui.chat_upload_cancel', { id: meta.id }).catch(() => {})}
            className="ch-icon-round"
          >
            <CloseIcon size={11} />
          </button>
        )}
      </div>
    </div>
  );
});

export const TrayRow = memo(function TrayRow({
  meta,
  showChatTitle,
}: {
  meta: ChatTrayMetaView;
  showChatTitle: boolean;
}) {
  return (
    <ProfileScope id={`chat-tray-row:${meta.id}`}>
      <TrayRowInner meta={meta} showChatTitle={showChatTitle} />
    </ProfileScope>
  );
});
