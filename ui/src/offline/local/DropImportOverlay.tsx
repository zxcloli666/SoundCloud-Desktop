import { memo } from 'react';
import { createPortal } from 'react-dom';
import { useSlice } from '../../core';
import { useT } from '../../i18n';
import { MusicNoteIcon } from '../../ui';
import './LocalParts.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const DropImportOverlay = memo(function DropImportOverlay() {
  const t = useT();
  const count = useSlice('local.import', (s) => s?.dragging ?? null);
  if (count === null || count <= 0) return null;

  return createPortal(
    <div className="loc-drop-ov" role="status" aria-live="polite">
      <div className="loc-drop-ov__card">
        <MusicNoteIcon size={38} />
        <div className="loc-drop-ov__title">{t('locDropOverlayTitle')}</div>
        <div className="loc-drop-ov__hint">{t('locDropOverlayHint')}</div>
        <span className="loc-drop-ov__chip">{t('locDropCount', { count })}</span>
      </div>
    </div>,
    portalRoot(),
  );
});
