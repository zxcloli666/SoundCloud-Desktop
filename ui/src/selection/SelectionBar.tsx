import { memo, useCallback, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import type { ExportEffects, ExportFormat } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import {
  CloseIcon,
  ExportPopover,
  FolderInputIcon,
  ListEndIcon,
  ListStartIcon,
  PlaylistAddIcon,
  ShuffleIcon,
} from '../ui';
import './SelectionBar.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const SelectionBarInner = memo(function SelectionBarInner() {
  const t = useT();
  const count = useSlice('ui.selection', (s) => s?.count ?? 0);
  const canShuffle = useSlice('ui.selection', (s) => s?.can_shuffle ?? false);
  const canQueue = useSlice('ui.selection', (s) => s?.can_queue ?? false);
  const canAddPlaylist = useSlice('ui.selection', (s) => s?.can_add_playlist ?? false);
  const canExport = useSlice('ui.selection', (s) => s?.can_export ?? false);
  const [exportOpen, setExportOpen] = useState(false);
  const exportBtnRef = useRef<HTMLButtonElement | null>(null);

  const onShuffle = useCallback(() => {
    void rpc('ui.selection_shuffle').catch(() => {});
  }, []);

  const onQueueNext = useCallback(() => {
    void rpc('ui.selection_queue_next').catch(() => {});
  }, []);

  const onQueueEnd = useCallback(() => {
    void rpc('ui.selection_queue_end').catch(() => {});
  }, []);

  const onAddToPlaylist = useCallback(() => {
    void rpc('ui.selection_open_picker').catch(() => {});
  }, []);

  const onExport = useCallback(
    (format: ExportFormat, effects?: ExportEffects) => {
      void rpc('ui.selection_export', {
        format,
        effects,
        dialog: { title: t('savePickFolder') },
      }).catch(() => {});
    },
    [t],
  );

  const onClear = useCallback(() => {
    setExportOpen(false);
    void rpc('ui.selection_clear').catch(() => {});
  }, []);

  if (count === 0) return null;

  return createPortal(
    <div className="sel-bar-wrap" data-ui="selection-bar">
      <div className="sel-bar">
        <span className="sel-bar__count" data-ui="selection-count">
          {count}
        </span>

        {canShuffle && (
          <button
            type="button"
            className="sel-bar__primary"
            data-ui="selection-shuffle"
            onClick={onShuffle}
          >
            <ShuffleIcon size={14} />
            <span>{t('selShuffle')}</span>
          </button>
        )}

        {canQueue && (
          <>
            <button
              type="button"
              className="sel-bar__btn"
              data-ui="selection-next"
              title={t('selPlayNext')}
              aria-label={t('selPlayNext')}
              onClick={onQueueNext}
            >
              <ListStartIcon size={15} />
              <span>{t('selPlayNext')}</span>
            </button>
            <button
              type="button"
              className="sel-bar__btn"
              data-ui="selection-last"
              title={t('selPlayLast')}
              aria-label={t('selPlayLast')}
              onClick={onQueueEnd}
            >
              <ListEndIcon size={15} />
            </button>
          </>
        )}

        {canAddPlaylist && (
          <button
            type="button"
            className="sel-bar__btn"
            data-ui="selection-playlist"
            title={t('addToPlaylist')}
            aria-label={t('addToPlaylist')}
            onClick={onAddToPlaylist}
          >
            <PlaylistAddIcon size={15} />
            <span>{t('addToPlaylist')}</span>
          </button>
        )}

        {canExport && (
          <>
            <button
              ref={exportBtnRef}
              type="button"
              className="sel-bar__btn"
              data-ui="selection-export"
              title={t('saveExportTitle')}
              aria-label={t('saveExportTitle')}
              onClick={() => setExportOpen((v) => !v)}
            >
              <FolderInputIcon size={15} />
            </button>
            <ExportPopover
              open={exportOpen}
              anchorRef={exportBtnRef}
              title={t('selExportTitle', { count })}
              onClose={() => setExportOpen(false)}
              onExport={onExport}
            />
          </>
        )}

        <button
          type="button"
          className="sel-bar__close"
          data-ui="selection-clear"
          title={t('selClear')}
          aria-label={t('selClear')}
          onClick={onClear}
        >
          <CloseIcon size={13} />
        </button>
      </div>
    </div>,
    portalRoot(),
  );
});

export const SelectionBar = memo(function SelectionBar() {
  return (
    <ProfileScope id="selection-bar">
      <SelectionBarInner />
    </ProfileScope>
  );
});
