import { memo, useEffect, useRef } from 'react';
import { rpc, useCapabilities, useMobileUi, useSlice } from '../core';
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
  const mobile = useMobileUi();
  const caps = useCapabilities();
  const localAlignEnabled = caps.lyrics_align && !mobile;
  const entryState = useSlice(
    `lyrics:${urn}` as `lyrics:${string}`,
    (e) => ({ status: e?.status ?? null, hasWords: e?.has_words ?? false }),
    (a, b) => a.status === b.status && a.hasWords === b.hasWords,
  );
  const startedLineOnlyRef = useRef(entryState.status === 'synced' && !entryState.hasWords);
  const lineOnly = entryState.status === 'synced' && !entryState.hasWords;

  useEffect(() => {
    if (mobile && lineOnly) {
      void rpc('ui.lyrics_sync_close').catch(() => {});
    }
  }, [mobile, lineOnly]);

  useEffect(() => {
    const done = startedLineOnlyRef.current
      ? entryState.status === 'synced' && entryState.hasWords
      : entryState.status === 'synced';
    if (done) {
      void rpc('ui.lyrics_sync_close').catch(() => {});
    }
  }, [entryState.status, entryState.hasWords]);

  const close = () => {
    void rpc('ui.lyrics_sync_close').catch(() => {});
  };

  const subtitle = artist && title ? `${artist} - ${title}` : (title ?? undefined);

  if (mobile && lineOnly) return null;

  return (
    <Modal
      open
      width={560}
      icon={<SparklesIcon size={17} />}
      title={lineOnly ? t('lySyncWordsDialogTitle') : t('lySyncDialogTitle')}
      subtitle={subtitle}
      closeLabel={t('close')}
      onClose={close}
    >
      <div data-ui="lyrics-sync-dialog" className="ly-sync-dlg">
        <div className="ly-sync-grid">
          {localAlignEnabled && <LyricsSyncLocalCard urn={urn} />}
          <LyricsSyncServerCard urn={urn} />
        </div>
        {localAlignEnabled && <LyricsSyncAutoBar />}
      </div>
    </Modal>
  );
});

export const LyricsSyncDialog = memo(function LyricsSyncDialog() {
  const dialog = useSlice('ui.lyrics_sync_dialog', (d) => d, sameDialog);
  if (!dialog?.open || !dialog.urn) return null;
  return (
    <LyricsSyncDialogBody
      key={dialog.urn}
      urn={dialog.urn}
      title={dialog.title}
      artist={dialog.artist}
    />
  );
});
