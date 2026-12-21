import { type CSSProperties, memo, type ReactNode, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatAlbumBox, ChatPendingAlbumView } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CloseIcon, RotateCcwIcon, TrashIcon, TriangleAlertIcon } from '../../ui';
import { tPlural } from '../threadFormat';
import { FailureAction } from './FailureAction';
import { MotionImage } from './MotionImage';
import { tileStyle, uploadErrorKey } from './mediaUtils';
import { ProgressRing } from './ProgressRing';
import { UploadThumb } from './UploadThumb';

export function AlbumFrame({
  box,
  overlay,
  children,
}: {
  box: ChatAlbumBox;
  overlay?: ReactNode;
  children: (index: number, style: CSSProperties) => ReactNode;
}) {
  return (
    <div
      data-ui="chat-album"
      className="ch-album"
      style={{
        width: `${box.width}px`,
        maxWidth: '100%',
        aspectRatio: `${box.width} / ${Math.max(1, box.height)}`,
      }}
    >
      {box.tiles.map((tile, index) => children(index, tileStyle(box, tile)))}
      {overlay}
    </div>
  );
}

export const PendingTile = memo(function PendingTile({
  id,
  style,
}: {
  id: string;
  style: CSSProperties;
}) {
  const t = useT();
  const upload = useSlice(`chat_upload:${id}`, (u) => u);
  if (!upload) return null;

  const failed = upload.state === 'failed';
  const done = upload.state === 'uploaded' || upload.state === 'committed';
  const waiting = upload.state === 'queued' || upload.state === 'reserved';

  return (
    <div
      data-ui="chat-upload-tile"
      data-state={upload.state}
      className="ch-album__tile ch-album__tile--up"
      style={style}
    >
      <UploadThumb src={upload.thumb} />
      {upload.motion && <MotionImage src={upload.motion} cover />}
      {!done && !failed && (
        <span className="ch-album__scrim">
          <ProgressRing fraction={upload.percent / 100} size={30} stroke={2.6} waiting={waiting} />
        </span>
      )}
      {failed && (
        <span className="ch-album__scrim is-failed" title={t(uploadErrorKey(upload.error))}>
          <TriangleAlertIcon size={18} />
        </span>
      )}
      {!done && (
        <button
          type="button"
          title={t('chGalUpCancel')}
          aria-label={t('chGalUpCancel')}
          onClick={(e) => {
            e.stopPropagation();
            void rpc('ui.chat_upload_cancel', { id }).catch(() => {});
          }}
          className="ch-album__tile-x"
        >
          <CloseIcon size={11} />
        </button>
      )}
    </div>
  );
});

export const PendingStatus = memo(function PendingStatus({
  convId,
  clientId,
  pending,
}: {
  convId: string;
  clientId: string;
  pending: ChatPendingAlbumView;
}) {
  const t = useT();
  const lang = useLang();
  const [confirmDiscard, setConfirmDiscard] = useState(false);
  const firstFailed = useSlice(
    pending.first_failed_id ? `chat_upload:${pending.first_failed_id}` : 'chat_upload:',
    (u) => (pending.first_failed_id ? u : undefined),
  );

  const retry = () => {
    if (pending.failed > 1) {
      void rpc('ui.chat_upload_retry_many', { ids: [...pending.ids] }).catch(() => {});
    } else if (pending.first_failed_id) {
      void rpc('ui.chat_upload_retry', { id: pending.first_failed_id }).catch(() => {});
    }
  };

  if (pending.failed > 0) {
    const label = tPlural(
      t,
      lang,
      pending.failed,
      'chGalUpFailedOne',
      'chGalUpFailedFew',
      'chGalUpFailedOther',
    );
    return (
      <div data-ui="chat-album-status" className="ch-album-status is-failed">
        <div className="ch-album-status__head">
          <TriangleAlertIcon size={13} />
          <span>{label}</span>
          {firstFailed && (
            <FailureAction action={firstFailed.failure_action} onRetry={retry} compact />
          )}
          {pending.failed > 1 && firstFailed?.failure_action === 'retry' && (
            <button type="button" onClick={retry} className="ch-fail-act is-compact">
              <RotateCcwIcon size={11} />
              <span>{t('chGalUpRetryAll')}</span>
            </button>
          )}
        </div>
        {firstFailed && (
          <div className="ch-album-status__reason">{t(uploadErrorKey(firstFailed.error))}</div>
        )}
        <div className="ch-album-status__discard">
          {confirmDiscard ? (
            <>
              <span>{t('chGalUpDiscardConfirm')}</span>
              <button
                type="button"
                onClick={() =>
                  void rpc('ui.chat_msg_discard', { conv: convId, client_id: clientId }).catch(
                    () => {},
                  )
                }
                className="ch-album-status__danger"
              >
                <TrashIcon size={11} />
                <span>{t('chGalUpDiscard')}</span>
              </button>
              <button
                type="button"
                onClick={() => setConfirmDiscard(false)}
                className="ch-album-status__cancel"
              >
                {t('chStoCancel')}
              </button>
            </>
          ) : (
            <button
              type="button"
              onClick={() => setConfirmDiscard(true)}
              className="ch-album-status__link"
            >
              <TrashIcon size={11} />
              <span>{t('chGalUpDiscard')}</span>
            </button>
          )}
        </div>
      </div>
    );
  }

  return (
    <div data-ui="chat-album-status" className="ch-album-status">
      <span>{t('chGalUpSending', { done: pending.done, total: pending.total })}</span>
    </div>
  );
});
