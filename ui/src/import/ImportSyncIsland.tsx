import { memo } from 'react';
import { createPortal } from 'react-dom';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { LoaderIcon } from '../ui';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const ImportSyncIsland = memo(function ImportSyncIsland() {
  const t = useT();
  const title = useSlice('import.sync', (s) =>
    s?.running ? (s.entries.find((e) => e.id === s.running)?.title ?? null) : null,
  );
  const idle = useSlice('import.state', (s) => (s?.phase ?? 'idle') === 'idle');

  if (!title || !idle) return null;

  return createPortal(
    <div className="imp-island-wrap">
      <div className="imp-sync-pill">
        <LoaderIcon size={14} className="sw-spin imp-sync-pill__spin" />
        <span className="imp-sync-pill__label">{t('impStepSyncing')}</span>
        <span className="imp-sync-pill__title">{title}</span>
      </div>
    </div>,
    portalRoot(),
  );
});
