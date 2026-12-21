import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { CloseIcon, LoaderIcon, PlusIcon, RotateCcwIcon } from '../../ui';
import { FailureAction } from './FailureAction';
import { uploadErrorKey } from './mediaUtils';
import { AlbumUndoBar, SkippedNote } from './SkippedNote';
import { StagedTile } from './StagedTile';

const FirstFailedLine = memo(function FirstFailedLine({
  id,
  failedCount,
  allIds,
}: {
  id: string;
  failedCount: number;
  allIds: readonly string[];
}) {
  const t = useT();
  const upload = useSlice(`chat_upload:${id}`, (u) => u);
  if (!upload) return null;

  const reason = t(uploadErrorKey(upload.error));
  const retry = () => {
    if (failedCount > 1) {
      void rpc('ui.chat_upload_retry_many', { ids: [...allIds] }).catch(() => {});
    } else {
      void rpc('ui.chat_upload_retry', { id }).catch(() => {});
    }
  };

  return (
    <div className="ch-staged__err">
      <span className="ch-staged__err-text">{reason}</span>
      <FailureAction action={upload.failure_action} onRetry={retry} compact />
    </div>
  );
});

export const StagedAlbum = memo(function StagedAlbum({
  convId,
  preparing,
  attachMax,
  attachFull,
}: {
  convId: string;
  preparing: number;
  attachMax: number;
  attachFull: boolean;
}) {
  const t = useT();
  const group = useSlice('ui.chat_upload_index', (idx) => idx?.staged_by_conv[convId] ?? null);
  const count = (group?.total ?? 0) + preparing;
  if (count === 0) return null;

  const statusText =
    preparing > 0
      ? t('chMedCompPreparing')
      : group && group.failed > 0
        ? t('chMedCompFailed')
        : group && group.done === group.total
          ? t('chMedCompReady')
          : t('chMedCompUploading');

  return (
    <div data-ui="chat-staged-album" className="ch-staged">
      <div className="ch-staged__head">
        <span className="ch-staged__status">{statusText}</span>
        <span className="ch-staged__count">
          {t('chMedCompCount', { count, max: Math.max(count, attachMax) })}
        </span>
        <div className="ch-staged__acts">
          {group && group.failed > 1 && (
            <button
              type="button"
              onClick={() =>
                void rpc('ui.chat_upload_retry_many', { ids: [...group.ids] }).catch(() => {})
              }
              className="ch-staged__link"
            >
              <RotateCcwIcon size={11} />
              <span>{t('chGalUpRetryAll')}</span>
            </button>
          )}
          <button
            type="button"
            title={t('chMedCompRemoveAll')}
            aria-label={t('chMedCompRemoveAll')}
            onClick={() => void rpc('ui.chat_album_cancel_start', { conv: convId }).catch(() => {})}
            className="ch-staged__clear"
          >
            <CloseIcon size={12} />
          </button>
        </div>
      </div>

      <div className="ch-staged__strip">
        {group?.ids.map((id) => (
          <StagedTile key={id} id={id} />
        ))}
        {Array.from({ length: preparing }, (_, idx) => (
          <div key={`prep-${idx}`} className="ch-staged-tile is-preparing">
            <LoaderIcon size={15} className="ch-spin" />
          </div>
        ))}
        {!attachFull && (
          <button
            type="button"
            title={t('chMedCompAdd')}
            aria-label={t('chMedCompAdd')}
            onClick={() => void rpc('ui.chat_attach_pick', { conv: convId }).catch(() => {})}
            className="ch-staged-add"
          >
            <PlusIcon size={15} />
          </button>
        )}
      </div>

      {group?.first_failed_id && (
        <FirstFailedLine id={group.first_failed_id} failedCount={group.failed} allIds={group.ids} />
      )}
    </div>
  );
});

export const ComposerMediaTray = memo(function ComposerMediaTray({
  convId,
  preparing,
  attachMax,
  attachFull,
}: {
  convId: string;
  preparing: number;
  attachMax: number;
  attachFull: boolean;
}) {
  return (
    <>
      <SkippedNote convId={convId} />
      <AlbumUndoBar convId={convId} />
      <StagedAlbum
        convId={convId}
        preparing={preparing}
        attachMax={attachMax}
        attachFull={attachFull}
      />
    </>
  );
});
