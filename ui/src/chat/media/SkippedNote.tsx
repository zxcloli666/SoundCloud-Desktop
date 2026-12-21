import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatSkipReason } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CloseIcon, TriangleAlertIcon } from '../../ui';
import { tPlural } from '../threadFormat';

function reasonKey(reason: ChatSkipReason) {
  if (reason === 'type') return 'chMedSkipType' as const;
  if (reason === 'full') return 'chMedSkipFull' as const;
  return 'chMedSkipInvalid' as const;
}

export const SkippedNote = memo(function SkippedNote({ convId }: { convId: string }) {
  const t = useT();
  const lang = useLang();
  const skipped = useSlice(`chat_compose:${convId}`, (c) => c?.skipped ?? null);
  if (!skipped || skipped.length === 0) return null;

  const title = tPlural(
    t,
    lang,
    skipped.length,
    'chMedSkipTitleOne',
    'chMedSkipTitleFew',
    'chMedSkipTitleOther',
  );

  return (
    <div data-ui="chat-skipped-note" className="ch-skip-note">
      <span className="ch-skip-note__ico" aria-hidden="true">
        <TriangleAlertIcon size={14} />
      </span>
      <div className="ch-skip-note__body">
        <span className="ch-skip-note__title">{title}</span>
        <span className="ch-skip-note__list">
          {skipped
            .slice(0, 3)
            .map((s) => `${s.name || t('chMedRowImage')}: ${t(reasonKey(s.reason))}`)
            .join(' · ')}
        </span>
      </div>
      <button
        type="button"
        title={t('chMedSkipDismiss')}
        aria-label={t('chMedSkipDismiss')}
        onClick={() => void rpc('ui.chat_attach_skipped_clear', { conv: convId }).catch(() => {})}
        className="ch-icon-round"
      >
        <CloseIcon size={12} />
      </button>
    </div>
  );
});

export const AlbumUndoBar = memo(function AlbumUndoBar({ convId }: { convId: string }) {
  const t = useT();
  const undo = useSlice('ui.chat_media_overlays', (o) =>
    o?.album_undo?.conv_id === convId ? o.album_undo : null,
  );
  if (!undo) return null;

  return (
    <div data-ui="chat-album-undo" className="ch-album-undo">
      <span>{t('chMedCompAlbumRemoved')}</span>
      <button
        type="button"
        onClick={() => void rpc('ui.chat_album_cancel_undo').catch(() => {})}
        className="ch-album-undo__btn"
      >
        {t('chMedCompUndo')}
      </button>
    </div>
  );
});
