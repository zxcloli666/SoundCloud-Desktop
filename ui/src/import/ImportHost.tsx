import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { FileTextIcon } from '../ui';
import { DropOverlay } from './DropOverlay';
import { ImportDialog } from './ImportDialog';
import { ImportIsland } from './ImportIsland';
import { ImportSyncIsland } from './ImportSyncIsland';

function isTextTarget(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null;
  return Boolean(el && (el.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName)));
}

export const ImportHost = memo(function ImportHost() {
  const t = useT();
  const dialogOpen = useSlice('import.state', (s) => s?.dialog_open ?? false);
  const dropping = useSlice('import.state', (s) => s?.dropping ?? false);

  useEffect(() => {
    const onPaste = (event: ClipboardEvent) => {
      if (isTextTarget(event.target)) return;
      const text = event.clipboardData?.getData('text')?.trim();
      if (!text || text.length > 600) return;
      void rpc('ui.import_paste', { text }).catch(() => {});
    };
    document.addEventListener('paste', onPaste);
    return () => document.removeEventListener('paste', onPaste);
  }, []);

  return (
    <>
      <ImportIsland />
      <ImportSyncIsland />
      {dialogOpen && <ImportDialog />}
      {dropping && (
        <DropOverlay
          icon={<FileTextIcon size={40} />}
          title={t('impDropFile')}
          chip=".txt · .csv · .tsv"
        />
      )}
    </>
  );
});
