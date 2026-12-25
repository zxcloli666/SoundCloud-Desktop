import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { LyricsSyncDialogView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Modal, SparklesIcon } from '../ui';
import { LyricsSyncAutoBar } from './LyricsSyncAutoBar';
import { LyricsSyncLocalCard } from './LyricsSyncLocalCard';
import { LyricsSyncServerCard } from './LyricsSyncServerCard';
import './LyricsSyncDialog.css';

function sameDialog(
  a: LyricsSyncDialogView | undefined,
  b: LyricsSyncDialogView | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.open === b.open && a.urn === b.urn && a.title === b.title && a.artist === b.artist;
}

const LyricsSyncDialogBody = memo(function LyricsSyncDialogBody({
  urn,
  title,
  artist,
}: {
  urn: string;
  title: string | null;
  artist: string | null;
}) {
  const t = useT();
  const synced = useSlice(`lyrics:${urn}` as `lyrics:${string}`, (e) => e?.status === 'synced');

  useEffect(() => {
    if (synced) {
      void rpc('ui.lyrics_sync_close').catch(() => {});
    }
  }, [synced]);

  const close = () => {
    void rpc('ui.lyrics_sync_close').catch(() => {});
  };

  const subtitle = artist && title ? `${artist} - ${title}` : (title ?? undefined);

  return (
    <Modal
      open
      width={560}
      icon={<SparklesIcon size={17} />}
      title={t('lySyncDialogTitle')}
      subtitle={subtitle}
      closeLabel={t('close')}
      onClose={close}
    >
      <div data-ui="lyrics-sync-dialog" className="ly-sync-dlg">
        <div className="ly-sync-grid">
          <LyricsSyncLocalCard urn={urn} />
          <LyricsSyncServerCard urn={urn} />
        </div>
        <LyricsSyncAutoBar />
      </div>
    </Modal>
  );
});

export const LyricsSyncDialog = memo(function LyricsSyncDialog() {
  const dialog = useSlice('ui.lyrics_sync_dialog', (d) => d, sameDialog);
  if (!dialog?.open || !dialog.urn) return null;
  return <LyricsSyncDialogBody urn={dialog.urn} title={dialog.title} artist={dialog.artist} />;
});
